
# cellophane

cellophane/c1a: a downloaded file whose checksum does not agree
1. (c1) The file is moved to quarantine, not deleted, and is never served.
2. (c1) It is fetched once more, and if that copy is wrong too the version is blocked until a person releases it.
3. (c1) The first hash ever seen for a version stays authoritative, even if upstream later publishes another.

cellophane/c1b: how hard the sync may lean on the public registries
1. (c1) At most four requests run at once against one upstream host.
2. (c1) A 429 answer pauses all requests to that host for the time given in Retry-After.
3. (c1) Files over 500 MB are fetched only between 22:00 and 05:00.

cellophane/c2a: keeping packages away from developers on legal grounds
1. (c2) AGPL, GPL and SSPL packages are blocked, while LGPL is allowed.
2. (c2) A package without any licence field is blocked.
3. (c2) A dual licence offered with OR passes if one of the choices is allowed.
4. (c2) A blocked request gets a 403 that names the licence, not a 404.

cellophane/c2b: packages the company publishes itself and their public namesakes
1. (c2) A public package with the same name as an internal one is never synced.
2. (c2) An internal version can be overwritten within an hour of its upload and never after.
3. (c2) An alert is raised when a public package with an internal name appears.

cellophane/c3a: versions that the public registry has withdrawn
1. (c3) A yanked version stays on disk and is served when asked for by exact version.
2. (c3) A yanked version is never chosen when a range is resolved.
3. (c3) A version yanked for malware is quarantined even if it is pinned.
4. (c1) The web page shows a notice whenever a version the mirror holds is yanked.
A. (c1, replaced) A version yanked upstream is deleted from our index and disk.

cellophane/c3b: what follows when a developer asks for a package we lack
1. (c3) The name is queued and fetched only after a person approves it.
2. (c3) A name is listed only once three different machines have asked for it.
3. (c3) A rejected name does not show up again for 180 days.

cellophane/c4a: carrying new material across to the disconnected network
1. (c4) A bundle holds the changes since the last bundle the offline side confirmed with a receipt.
2. (c4) Bundles are numbered and the import refuses a gap, naming the number it expects.
3. (c4) The pieces of a bundle are 16 GB.
4. (c4) All pieces are verified before anything is written to the offline store.
5. (c1) Every bundle comes with a plain text list of its contents for the security staff.
A. (c1, replaced) A bundle holds the changes since the last bundle written.
B. (c1, replaced) The pieces of a bundle are 4 GB.

cellophane/c4b: using the security team's feed of known vulnerabilities
1. (c4) Only critical advisories block a version; lower ones only show a warning.
2. (c4) A team's exception for a blocked version expires after 14 days.
3. (c4) Every bundle carries the advisory file, even when no package has changed.

cellophane/c5a: freeing disk space by removing stored packages
1. (c5) Only versions not downloaded for 400 days are removed.
2. (c5) Versions listed in an uploaded release lockfile are never removed.
3. (c5) The newest version of a package is never removed.
4. (c5) Pruning runs only when started by hand, after showing the list.
5. (c2) Internal packages are never pruned.
A. (c2, replaced) Versions not downloaded for 90 days are removed.

cellophane/c5b: which upstream releases are worth copying at all
1. (c5) Pre-releases are skipped unless a team asks for that specific package.
2. (c5) Only the last three major lines of a package are synced.
3. (c5) Only Linux builds for x86 and arm64 are fetched.

cellophane/c6a: credentials that build servers present to the mirror
1. (c3) A token belongs to a team, not to a machine.
2. (c3) A team token can only download; publishing needs a separate one.
3. (c6) Tokens expire after 90 days.
4. (c6) On rotation the old token keeps working for 7 days beside the new one.
5. (c6) Logs show the team name and never the token.

cellophane/c6b: when new releases become visible in the listing clients read
1. (c6) The index lists only files that are on disk and verified.
2. (c6) A new release is listed only 48 hours after its files have been verified.
3. (c6) If a package's sync fails partway, its old index keeps being served.

Notes from c1:
#1 A file whose sha256 does not match is moved to a quarantine directory and is never served; it is kept, not deleted, because it is evidence.
#2 After a sha256 mismatch the sync refetches the file from upstream once, and if the second copy is also wrong the version is blocked until a human releases it.
#3 The first sha256 hash ever recorded for a package version is authoritative, and a later change of that hash upstream is treated as a mismatch.
#4 The python index banned the sync for an hour because the sync ran 64 parallel fetches against it with immediate retries.
#5 At most 4 fetches run at once per upstream host, to avoid another ban from the python index.
#6 On an HTTP 429 response the sync waits for the time given in Retry-After for the whole upstream host, not only for the one request.
#7 Files over 500 MB are fetched only between 22:00 and 05:00, because the office line is shared.
#8 The release build is run with `make release`.
#9 `make release` cleans dist/ before it builds.
#10 A version yanked upstream is removed from our index and from disk at the next sync.
#11 The developer wants the web page to show a notice whenever a version the mirror holds is yanked, because people should know.
#12 The web page lists each yanked version the mirror held, with its date.
#13 The sync log should show one line per package rather than one line per file.
#14 The offline bundle export tool is written in Rust.
#17 The offline bundle comes with a plain text manifest listing its contents, because the security team reads it first.

Notes from c2:
#48 Legal wants GPL-licensed packages kept out of the mirror.
#49 The licence block list holds AGPL, GPL and SSPL, and LGPL is allowed.
#50 The licence block list is kept in the config file, not hardcoded.
#51 A package with no licence field is blocked, while a dual-licence OR expression passes if any of its choices is allowed.
#52 The blocked-licence reason line follows the 403 error in npm's verbose log.
#53 An internal package name shadows the upstream package of the same name completely, and the sync skips it, because a public twin of an internal name is the classic attack.
#54 An internal package version may be re-uploaded only within 1 hour of its first upload, because releases are sometimes fat-fingered; after that a new version must be published.
#55 The sync checks names only and shows an alert on the web page when a public package with the name of an internal package appears, because somebody may be fishing.
#57 Internal packages are never pruned, because they cannot be re-fetched from anywhere.

Notes from c3:
#228 Yanked package versions are kept on disk and served when requested by exact version, but are hidden from version resolving so no range picks them.
#229 A version yanked for malware is moved to quarantine even if something pins it.
#230 Requests for packages the mirror does not hold are recorded in a queue shown on an approval page, and nothing is fetched automatically; someone approves each one.
#231 A missing package name appears on the approval page only after requests from three different machines, because typos would otherwise flood it.
#232 A rejected missing-package name is suppressed from the approval page for 180 days.
#233 The SQLite writer of the package mirror has a busy timeout of 5 seconds, because without one it failed with 'database is locked'.
#234 Bearer tokens for the build servers belong to a team, not to a machine, because build machines are thrown away daily.
#235 Team tokens are read-only and can only download; publishing internal packages requires a separate publish token.
#237 The mirror's web page shows times in the browser's time zone instead of UTC.

Notes from c4:
#238 The offline side returns a receipt file confirming which bundles it has received, and the offline bundle contains only the changes since the last bundle that side confirmed, not since the last bundle written. Until 2026-09-11: the offline bundle contained only the changes since the last bundle.
#239 The offline bundle exporter advances its state only when a receipt is read in.
#240 Each offline bundle has a sequence number, and the importer stops on a gap and names the sequence number it expects.
#241 The offline bundle is split into 16 GB pieces because the offline import station now reads exFAT. Until 2026-09-11: the pieces were 4 GB because the import station only read FAT32.
#242 The offline bundle import verifies all pieces before writing anything, and writes nothing if one fails, because a half-done import was a problem.
#243 The security team sends an advisory feed that the mirror uses to block affected package versions.
#244 The security advisory feed is in JSON lines format, with one advisory per line.
#245 Only critical advisories block a build, and high and lower advisories only show a warning on the web page, because otherwise nothing would build.
#246 A team can be given an exception for a blocked advisory, and the exception expires after 14 days.
#247 Every offline bundle carries the current advisory file, even if no packages changed.
#248 The sync tool's -v flag gives verbose output and -vv gives per-file output.

Notes from c5:
#359 The team uses a compiler package only for the yearly firmware release, so a prune window of 90 days removed it.
#360 `cello prune` removes package versions with no download in the last 400 days. Until 2026-11-28: 90-day download window.
#361 Package versions listed in a release lockfile that someone uploaded are never removed by `cello prune`.
#362 `cello prune` never removes the newest version of a package, even if nobody downloads it.
#363 `cello prune` must not run on a schedule; it runs only when the developer starts it manually, after showing the list of versions to be removed.
#364 The healthcheck reported unhealthy during syncs because it waited for the sync's lock and timed out, so it now reads a cached status instead.
#365 The sync skips pre-release versions of packages, and includes them only for a specific package that a team asks for, because about 3000 nightly versions are not needed.
#366 Some old packages use two-part versions such as '1.0', which the semver parser rejected, so the sync pads them to three parts before parsing.
#367 The sync keeps only the three latest major version lines of each package.
#368 The sync keeps only Linux x86_64 and arm64 artifacts, because the team has no macs or windows machines.

Notes from c6:
#369 Team tokens expire 90 days after creation, as audit confirmed. Until 2026-11-30: team tokens do not expire for now.
#370 When a team token is rotated, the old and new tokens both stay valid for 7 days, so builds are not cut off at rotation.
#371 Request logs record the team name and never the token.
#372 Tailwind's purge removed the badge colour because its class name was built from a string.
#373 A release is listed in the package index only once its files are verified on disk and 48 hours have passed, because bad uploads get pulled fast.
#374 If rebuilding a package's index fails halfway, the previous index stays in place and the package is retried on the next run, so a partial index is never published.

# crayon

crayon/c1a: a child who does not turn up in the morning
1. (c1) Parents can excuse a child in the app until 8:00.
2. (c1) At 9:30 both parents of a child missing without excuse are sent a message.
3. (c1) If nobody answers within 30 minutes, the office gets a task to phone.

crayon/c2a: keeping food allergies safe between families and the kitchen
1. (c2) Each child with an allergy gets a red card with name and photo for the plate.
2. (c2) The hanging kitchen sheet shows only first names and groups.
3. (c2) An added allergy counts immediately, but removing one needs an uploaded doctor's note.

crayon/c2b: children who are ill and when they may come again
1. (c2) A temperature of 38.0 or more counts as fever.
2. (c2) A child returns only after 24 hours without fever and without medicine.
3. (c2) A second case of one illness in a group within a week is announced to that group's parents without names.

crayon/c3a: telling the caterer how many lunches to bring
1. (c1) The order goes to the caterer at 8:15.
2. (c3) Nothing is taken off the order after it has been sent.
3. (c3) Every order includes two spare vegetarian portions.
4. (c3) A child who arrives after the order gets a spare and is flagged.

crayon/c3b: looking after the children during the midday sleep
1. (c3) Sleeping children under two are checked every 15 minutes, each recorded by tapping their name.
2. (c3) Children over four who are still awake after 20 minutes go to the quiet corner.
3. (c3) No child is woken before 14:30 unless a parent has asked for it.

crayon/c4a: who is allowed to take a child home
1. (c1) A child is never handed to anyone not on the list, even if a parent phones.
2. (c1) A one-day person shows an identity card and staff tick that they saw it.
3. (c4) A one-day person can be added until 30 minutes before closing.
4. (c4) Nobody under 14 can be entered as a collector.
A. (c1, replaced) A one-day person can be added only until 14:00.

crayon/c4b: pictures of the children shared with the families
1. (c4) A photo tagging a child without consent is not uploaded at all.
2. (c4) After consent is withdrawn, the child's old photos leave the parents' feed the same day.
3. (c4) Parents can only view photos, not download them.

crayon/c5a: families who collect their child after closing time
1. (c5) A pick-up counts as late only after 15 minutes of grace.
2. (c2) After 20 minutes staff call the second contact instead of ringing the first again.
3. (c5) Lateness is timed by the door tablet's clock.
4. (c5) The third late pick-up in a month makes a note for the director, with no fee.
A. (c2, replaced) A pick-up counts as late after 5 minutes of grace.

crayon/c5b: how full a group may be when children are moved
1. (c5) A group may be one over its limit for at most 30 minutes.
2. (c5) A child under two counts as two places.
3. (c5) The over-limit warning goes to the director, not to the staff tablet.

crayon/c5c: giving medicine to a child during the day
1. (c5) No medicine is given without a form signed by a parent.
2. (c5) After the form's end date no dose can be recorded.
3. (c5) Two staff members confirm each dose.
4. (c5) An adrenaline pen needs only one person.

crayon/c6a: the little report on a child's day for parents
1. (c6) A child's diary is sent at the moment the child is checked out.
2. (c3) A note never names the other child involved in a fight or bite.
3. (c6) An injury does not wait for the diary; the parent is phoned right away.
A. (c3, replaced) The diary is sent to parents at 16:00.

crayon/c6b: keeping track of everyone on an outing
1. (c6) Heads are counted at departure, at arrival and on return.
2. (c6) A trip cannot be closed while any child is unticked, with no override.
3. (c6) A child without a signed slip stays with a group that is entered before departure.

Notes from c1:
#76 Parents can excuse a child in the app until 8:00.
#77 The message about a child who is neither checked in nor excused goes to both parents, not only to the first parent in the list.
#78 If no parent answers within 30 minutes, the office gets a task to phone the parents.
#79 The children list is sorted by first name, because the school never uses surnames.
#80 Two children with the same first name are shown with the first letter of their surname, for example Lia B. and Lia M.
#81 Each child has a list of people allowed to collect them, and each listed person's photo shows on the tablet at the door.
#82 Staff compare the face of the person collecting a child with the photo on the tablet.
#83 A child whose collector is not on the allowed list stays, even if the mother phones to say it is fine, so there is no override by phone call.
#85 A one-day collector shows an identity card at the door, and staff tick at check-out that they saw it.
#86 The caterer is emailed at 8:15 each morning with the number of children expected that day, instead of the numbers being sent by hand.

Notes from c2:
#185 Each child with an allergy gets its own red card with name and photo on the kitchen printout, to be put on the plate.
#186 The main day sheet, which hangs where delivery people can see it, shows only children's first names and groups, never full names.
#187 The kitchen printout is set to A4 paper, because the Letter setting cut off the right side on the kitchen printer.
#188 Adding an allergy takes effect immediately with no checks, while removing an allergy needs a doctor's note uploaded and stays pending until one is attached.
#189 A child with a fever of 38.0 or higher is blocked from check-in, and may come back only after 24 hours without fever and without medicine, which the parent confirms.
#190 If a second child in the same group gets the same illness within seven days, all parents of that group receive an anonymous notice without names.
#191 Pickups after 17:05 are marked late, giving a 5-minute grace period after the 17:00 closing.
#192 For a late pickup whose first contact does not answer, the tablet shows the second contact to call at 17:20, rather than ringing the first contact again.

Notes from c3:
#249 After the lunch order is sent to the caterer, the meal count is fixed and is not reduced when children are marked sick later.
#250 Every caterer order includes 2 extra vegetarian portions as spares.
#251 A child checked in after the caterer order is given a spare and flagged in the meal log, so the developer can see how often this happens.
#252 A save rejected with ActiveRecord::StaleObjectError happened because two tablets saved the same child record at once, and the tablet now reloads the record and retries the save.
#253 Each sleeping child under two must be checked every 15 minutes by tapping that child's name on the tablet, one child at a time.
#254 A child over four who lies awake in the sleeping room may go to the quiet corner after 20 minutes, and the tablet suggests this after 20 minutes awake.
#255 Nobody is woken from sleep before 14:30 unless a parent has requested it in the app.
#256 The tablet's wake list used to re-render in full on each change, which made it jump, so each row is now keyed per child and only the changed row moves.
#257 The group overview shows a small cake icon next to each child whose birthday is today.
#259 In the parent diary, names of other children are replaced with 'another child' before sending, so a note about a fight or a bite never says who the other child was.

Notes from c4:
#280 A parent can add a one-day collector in the app until 16:30, which is 30 minutes before closing, because a mum's meeting overran past 14:00. Until 2026-10-07: one-day collector entries until 14:00.
#281 Nobody under 14 may be entered as a collector, for one-day or permanent entries, because an 11-year-old brother had been entered.
#282 The iOS build failed because its provisioning profile had expired, and it has to be renewed in the developer account, while the project settings are fine.
#283 The iOS release config had the test bundle identifier, which caused a bundle id mismatch, and it is set to the production identifier.
#284 The app version is 1.8 on both iOS and Android.
#285 A photo tagged with a child who has no photo consent cannot be uploaded at all, because two families said no to photos, and the upload screen names that child as the reason.
#286 The server makes small thumbnail versions of photos and the parents' feed shows them, because the app was loading full-size images that were too slow on old phones.
#287 When a parent withdraws photo consent for a child, all photos tagged with that child are hidden from the parents' feed immediately.
#288 Parents can only view photos in the app with no download button, because other people's children appear in the photos.
#289 Photo image links in the parents' app expire after a few minutes.

Notes from c5:
#290 The time of a late pickup comes from the door tablet's check-out stamp, which staff cannot edit, because staff disagreed about whose watch was right.
#291 The third late pick-up in a calendar month creates a note for the director with no fee attached, because the director wants to talk to the parents first.
#292 The children CSV export carries a byte order mark, because Excel needed one to show UTF-8 umlauts correctly.
#293 Dates of birth in the children CSV export are written as ISO dates, because Excel turned other date formats into numbers.
#294 A group may be one child over its limit for at most 30 minutes, after which it is flagged; going over is not blocked, because children are shuffled between groups when someone is ill.
#295 A child under two counts as two places in a group's count.
#296 The over-limit warning for a group goes only to the director's screen, not to the staff tablet, because staff cannot fix it and it only stresses them.
#297 A medicine dose may be recorded only against a form signed by the parent, so without a signed form no medicine is given.
#298 A medicine form has an end date, and after it the tablet refuses any further dose, because a cough syrup was once given for three extra weeks.
#299 Each medicine dose must be confirmed by two different staff members, each with their own tap.
#300 An emergency adrenaline pen dose is recorded with a single person's confirmation, entered afterwards if need be, so that nobody has to hunt for a colleague.

Notes from c6:
#309 Each child's daily diary is sent to parents when that child is checked out, not at 16:00, because children were still playing at 16:00 and fell off the climbing frame at 16:30. Until 2026-10-21: sent to parents in one bundle at 16:00.
#310 An injury is not held back for the daily diary; recording an injury immediately prompts staff on the tablet to phone the parent, showing the parent's number.
#311 The forest trip takes place in May, and last year its headcounts were done on fingers.
#312 Trip mode takes three headcounts: when leaving, on arrival at the forest, and back at the house.
#313 A trip cannot be closed while any child is unticked, and the team does not want a 'close anyway' override.
#314 Children without a signed slip stay behind on a trip, and the host group they stay with must be entered before the trip can start.
#315 Trip mode controls must be large enough to tap with gloves, so each child is a full-width row that can be tapped anywhere.

# halter

halter/c1a: which horses may be given to a rider of a certain size
1. (c1) A rider's weight plus 10 kg for tack must not exceed the horse's maximum load.
2. (c1) A child's weight older than six months is asked for again at booking.
3. (c1) If no horse fits, none is assigned and the instructor gets a flag.

halter/c2a: planning when each horse sees the farrier
1. (c2) A shod horse is listed for the farrier seven weeks after its last shoeing.
2. (c2) An unshod horse is listed every ten weeks.
3. (c2) Listed horses get no lessons between 9 and 12 on the farrier's day.

halter/c2b: which horses may be put out together in the paddocks
1. (c2) Mares and geldings are never in the same paddock.
2. (c2) Horses listed as a fighting pair have at least one paddock between them.
3. (c2) A new horse has a paddock to itself beside the others for two weeks.

halter/c3a: how much work a horse or pony may be booked for
1. (c1) Every horse has one full day a week without lessons.
2. (c3) Horses do at most three lessons a day, and ponies a fourth only if it is on the lead rein.
3. (c3) There are at least 30 minutes between two lessons of the same horse.
4. (c3) A jumping lesson counts as two towards the daily limit.
A. (c1, replaced) Every horse and pony does at most three lessons a day.

halter/c3b: which saddle and bridle a horse goes out with
1. (c3) A saddle belongs to one horse, or to two at most if the fitter approved it.
2. (c3) Bridles are never shared between horses.
3. (c3) A horse whose saddle is in repair only does lead-rein or lunge lessons and borrows no other saddle.

halter/c4a: whether a cancelled lesson is used up from the rider's block
1. (c4) A cancellation less than 12 hours before the start uses up the lesson.
2. (c1) A cancellation because of illness does not use up the lesson, even when late.
3. (c4) At most two late illness cancellations per block are free.
4. (c4) When the school cancels, the lesson never counts and the rider gets first pick of free slots for a week.
A. (c1, replaced) A cancellation less than 24 hours before the start uses up the lesson.

halter/c4b: when a rider is moved up to the next level
1. (c4) All skills of the level must be ticked and a second instructor must sign.
2. (c4) Skill ticks older than a year do not count.
3. (c4) The system never lowers a rider's level.

halter/c5a: who changes a horse's ration and how the change shows
1. (c2) Only the head of yard edits feeding plans, from the office and never on the tablet.
2. (c5) A change to a plan starts with the next evening feed.
3. (c5) Changed lines show in yellow on the tablet for three days.
A. (c2, replaced) A change to a plan starts with the next morning feed.

halter/c5b: what happens when a horse is seen to be limping
1. (c5) Anyone, including stable children, can report it, and the horse is pulled from lessons at once.
2. (c5) Only the head of yard can put the horse back to work.
3. (c5) For a week after its return the horse does walk and trot only, with no jumping.

halter/c5c: how ponies and children are booked for holiday camp weeks
1. (c5) Two ponies are always kept out of a camp for the regular lessons.
2. (c5) There are at most two campers for each reserved pony.
3. (c5) Children under six cannot be booked into a camp.
4. (c5) Camp ponies are not ridden on Wednesday afternoon.

halter/c6a: the conditions under which a ride out of the yard happens
1. (c3) Only riders who have cantered in at least ten lessons at the school may join.
2. (c3) A group has at most five riders, and with anyone under 16 a second adult rides at the back.
3. (c6) The ride must be back 45 minutes before sunset.
4. (c6) The leader can call it off for frozen ground in the morning, and nobody loses a lesson.

halter/c6b: what the instructors' list of the day shows in the barn
1. (c6) An offline copy more than two hours old is greyed out.
2. (c6) Riders appear by first name only, numbered where two share it, with no phone numbers.
3. (c6) The list is sorted by horse, not by time.

Notes from c1:
#100 A rider fits a horse only if the rider's weight plus 10 kg for the saddle and tack stays under that horse's maximum load.
#101 For riders under 18, a recorded weight older than six months must be asked for again during booking.
#102 When no horse fits a rider, the lesson slot is left without a horse and flagged for the instructor, and the biggest horse is never picked instead.
#103 A horse may take at most three lessons a day and must have one full day a week with no lessons, because the horse Juno once did four lessons on one Saturday.
#106 The lesson slot schema was renamed LessonSlot because the developer kept confusing it with the paddock.
#107 The database table for lesson slots still has its old name, so the LessonSlot rename needed no migration.

Notes from c2:
#133 The tablet's sync request has a ten second timeout with one retry, because the old two second timeout was too short for the barn wifi and caused 'context deadline exceeded' errors.
#134 The farrier visits the yard every other Thursday.
#135 Each shod horse is put on the farrier's visit list seven weeks after its last shoeing.
#136 Barefoot horses are put on the farrier's visit list every ten weeks, because they only need trims.
#137 A horse on the farrier's list is blocked from lessons from 9:00 to 12:00 on the farrier's day, because the yard is chaos otherwise.
#138 A single test file is run with mix test followed by its file path, and a single test with a colon and its line number after the path.
#139 Dates on the horse page are shown in day-month-year order through the shared date helper.
#140 Times are formatted with the shared format_time helper in the same module as the shared date helper.
#141 Horses that must not share a paddock need at least one paddock between them, and mares must never be in a group with geldings because the fence is not up to it.
#142 Rocket and Duke must not share a paddock because they kick each other.
#143 A new horse stays alone in its own paddock, next to the other horses, for its first two weeks (14 days).
#144 The developer decided not to strip debug symbols from the tablet build, which is about 12 MB, because the stripped binary would only be about 8 MB.
#145 Only the head of yard may change a horse's feeding plan, and only from the office PC; the tablet view is read-only for everyone, including stable hands.
#147 The tablet shows each horse's morning, noon and evening feed from the feeding plan in the app, because the feed room board gets wiped and nobody knows what each horse gets.
#148 The tablet service had formatted times in UTC, which made its clock an hour off, and it now uses the school's time zone.

Notes from c3:
#160 The Erlang version is pinned in .tool-versions and on the server, because the build machine had an older Erlang release than the lock file expects, which broke compiling :telemetry_poller.
#161 A pony may take four lessons in a day, but the fourth must be a lead-rein lesson, because ponies carry tiny children at walk; horses stay at three.
#162 A horse must have at least 30 minutes between the end of one lesson and the start of the next.
#163 A jumping lesson counts as two lessons towards a horse's daily limit.
#164 The week view was slow because it loaded each horse's lessons in a separate query.
#165 Dialyzer was slow on CI because its type cache was rebuilt on every run.
#166 Saddles were being swapped between horses, which gave horses sore backs, so tack is now tracked per horse.
#167 A saddle belongs to one horse, or to two horses only when the fitter has approved sharing it.
#168 A bridle belongs to exactly one horse and is never shared.
#169 While a horse's saddle is out for repair, the horse can only be booked for lead-rein or lunge lessons, and no other saddle is borrowed for it.
#170 The team wants hacks, which the developer also calls outrides, to be bookable online.
#171 Booking a hack requires the rider to have at least ten past lessons in which cantering was ticked.
#172 A hack takes at most five riders, and when any rider is under 16 a second adult must be assigned as rear rider before the hack can be confirmed.

Notes from c4:
#193 For after-school lessons, a cancellation made less than 12 hours before the lesson start counts the lesson as taken and uses it up from the rider's block, because a 24-hour cut-off is silly for those lessons. Until 2026-08-28: a cancellation made less than 24 hours before the lesson start counts the lesson as taken.
#194 The booking page shows the cancellation cut-off beside the cancel button, because a parent said nobody had told her about the cut-off.
#195 Each rider's block allows two late cancellations given as illness that do not count as taken, because the illness reason was being abused; any further late illness cancellation in the same block counts as taken. Until 2026-08-28: a cancellation the parents give as illness never counts as taken, however late it comes.
#196 When the school cancels a lesson, for example because a horse is lame, the lesson never counts as taken and the affected riders get first pick of the free slots for seven days.
#197 The cancel confirmation message once showed raw HTML on phones because it was escaped twice in the template, and its test only checked that the page loaded, so the test now checks the rendered text.
#198 The upgrade of the phoenix_html dependency to its new major version is planned for later, on its own branch, and until then the version stays as it is.
#199 A rider moves up a level only when all skills for that level are ticked and a second instructor has signed.
#200 Skill ticks older than twelve months do not count towards moving a rider up, because instructors forget skills.
#201 The system never lowers a rider's current level automatically, because parents would explode.
#202 The skills list of a level is shown in a fixed order by position, because it used to reshuffle after each save.

Notes from c5:
#260 The evening feed buckets for the horses are made up after lunch.
#261 A change to a horse's feeding plan takes effect from the next evening feed, since the evening buckets are made after lunch. Until 2026-09-15: takes effect from the following morning feed, never mid-day.
#262 The tablet should highlight changed feed lines in yellow for three days after they take effect.
#263 Anyone at the tablet, including stable kids, can report a horse as lame, and the horse is removed from upcoming lessons at once.
#264 Only the head of yard may return a horse reported as lame to work.
#265 For seven days after a lame horse returns to work, it may only be booked for walk and trot lessons, not jumping or canter lessons.
#266 Summer camp weeks reserve all ponies except two, which stay free for the regular lessons.
#267 Each reserved camp pony serves two campers, who take turns riding it.
#268 Camp bookings require the child to be six or over.
#269 The camp ponies are not ridden on Wednesday afternoons.

Notes from c6:
#270 When the hack leader cancels a hack on the morning because the ground is frozen, it counts as a cancellation by the school, so nobody loses a lesson.
#271 Sunset times for the hack booking rule are calculated in Elixir from the date and the yard's rough position in the config, with no outside API call.
#272 The team wants compiler warnings to fail the build.
#273 CI compiles with warnings as errors, so any compiler warning fails the build.
#274 The barn wifi drops all the time, which is why the Go service keeps a local copy of the instructors' day list to show when offline.
#275 When the local copy of the instructors' day list is more than two hours past its last sync, the whole list is shown greyed out.
#276 Surnames and phone numbers are kept off the tablet's instructors' day list, because the tablet hangs in the aisle where anyone walks by.
#277 Riders on the tablet's instructors' day list are shown by first name only, with a number added where two share a name.
#278 The tablet's instructors' day list is grouped by horse, with each horse's lessons in time order, because instructors tack up by horse.
#279 CI reads the Go version from go.mod, so it uses the same Go version as the developer's build.

# lanyard

lanyard/c1a: when the night's patrol rounds begin and who learns of it
1. (c1) Each round starts at a random moment within 25 minutes either side of its planned hour.
2. (c1) Two rounds of the same night are always at least 50 minutes apart.
3. (c1) The guard is shown the next start time no earlier than 10 minutes before it.

lanyard/c2a: how scans and pictures get to the server from places without signal
1. (c2) Scans are timed by the handheld's monotonic clock, not by its adjustable wall clock.
2. (c2) Scans that sync late never raise a missed-checkpoint alert after the fact.
3. (c2) Scans are sent over any connection at once, while photos wait for the gatehouse wifi.

lanyard/c3a: what follows when a checkpoint on a round is not scanned
1. (c3) A checkpoint counts as overdue 15 minutes after its expected time.
2. (c3) The boiler house and the chemical store are overdue already after 8 minutes.
3. (c1) The guard's handheld buzzes first, and the supervisor is alerted only 2 minutes later.
4. (c3) Checkpoint timers are paused while the guard has an incident open.
A. (c1, replaced) A checkpoint counts as overdue 8 minutes after its expected time.

lanyard/c3b: handling a door that a guard finds standing open
1. (c3) The guard photographs the open door before closing it.
2. (c3) An open fire door on the loading side is reported to the factory's duty manager at once.
3. (c3) Other open doors wait for the morning report.
4. (c3) A door found open three nights in a row is flagged to the client contact.

lanyard/c4a: how one night guard hands the site over to the next
1. (c2) The outgoing guard cannot end the shift until the incoming guard has scanned the gatehouse tag.
2. (c4) After 20 minutes of waiting, the supervisor may release the outgoing guard and must record a reason.
3. (c4) The incoming guard acknowledges open incidents one at a time, with no bulk accept.

lanyard/c4b: privacy of people who appear in pictures of incidents
1. (c4) Faces are blurred before the client sees a photo.
2. (c4) The unblurred original is deleted after 30 days.
3. (c4) Only the area manager can open an original, and every opening is logged.

lanyard/c4c: a checkpoint tag that is broken or cannot be read
1. (c4) An unreadable checkpoint counts as visited only with a photo of the tag.
2. (c4) No more than two checkpoints in one round may be marked unreadable.
3. (c4) A tag still unreadable after two nights goes on the technician's list.

lanyard/c5a: detecting that a guard alone on site may be hurt
1. (c5) The pre-alarm starts after three minutes without movement.
2. (c2) The guard cancels by holding the side key for two seconds, not by touching the screen.
3. (c2) An uncancelled pre-alarm reaches the supervisor after 30 seconds.
4. (c5) After a gatehouse scan, detection is off until another checkpoint is scanned.
A. (c2, replaced) The pre-alarm starts after 90 seconds without movement.

lanyard/c5b: people of the factory or its contractors present during the night
1. (c5) A person not on the factory's list is logged, and the guard is told not to challenge them alone.
2. (c5) The cleaning firm is entered as a group with a headcount, without names.
3. (c5) The list of expected people expires at 06:00.

lanyard/c5c: what the handheld's charge level means for a guard's round
1. (c5) A round cannot be started below 35 percent battery.
2. (c5) Below 15 percent, photo uploads stop while scans and alarms continue.
3. (c5) Swapping handhelds mid-round does not restart the round or its timers.

lanyard/c6a: the monthly account of patrol work that goes to clients
1. (c3) Every missed checkpoint is listed with its reason.
2. (c3) Guards appear by badge number only, never by name.
3. (c6) The area manager must approve the report before it is sent, by the 5th at the latest.
4. (c6) Misses caused by the client's locked doors are counted separately and not against compliance.
A. (c3, replaced) The report is mailed to the client automatically on the 1st of the month.

lanyard/c6b: what a guard does when the factory's alarm panel goes off
1. (c6) On an intrusion alarm a guard never goes alone but waits for a second guard or the supervisor.
2. (c6) On a fire alarm the guard goes to the gatehouse to open the gate for the brigade, not to the zone.
3. (c6) Only the supervisor can silence an intrusion alarm.

Notes from c1:
#28 The nfc-helper dependency in the handheld app's version catalog pointed at a snapshot that is no longer published, so it is pinned to the last tagged release.
#29 The old sync service in the handheld app's manifest is set to not exported, because nothing outside the app calls it.
#30 The vendor's scanner driver jar in the handheld app's libs folder is kept and noted in a readme line, while an unused barcode library was removed.
#31 Guard round start times are drawn at random within 25 minutes either side of the planned hour, because every thief in the county can set a watch by a full hour.
#32 At least 50 minutes must separate two guard rounds of the same night, and the start draw is redone if it falls closer.
#33 The guard's handheld must not see the whole night's round times, because guards tell each other and people outside then know them, so the server sends each round's start time only 10 minutes before it starts.
#34 The planner test was flaky, failing about 1 run in 10, because it used an unseeded random source; the generator is now passed in and the test fixes the seed.
#35 The full test run on CI takes about six minutes, four of them compiling the Android module.
#36 A checkpoint scan that is 8 minutes overdue makes the handheld vibrate to buzz the guard, and the supervisor is alerted only if there is still no scan 2 minutes later, because guards often just walked past the tag.
#37 clock_test assumed summer time and so failed after the clocks changed, which is why it now uses a fixed zone offset.

Notes from c2:
#87 The tunnel under hall 3 has no mobile signal at all.
#88 Scans are kept in a local queue on the handheld and retried until the server confirms them, because scans made in the hall 3 tunnel would otherwise vanish.
#89 Each queued scan is stamped with the handheld's monotonic elapsed-time counter instead of the wall clock, because a guard may set the wall clock forward, and the server works out the real time from its own clock at sync.
#90 Scans that reach the server late must never raise checkpoint alerts for the time they were made.
#91 The handheld's offline scan queue is stored in Room, and the Room schema is exported so that migrations can be tested.
#92 The Room entity for queued scans is named PendingScan, not Item.
#93 Queued scans are sent over any connection including mobile data, while photos wait in a separate queue and are sent only over the gatehouse wifi, because a large photo can hold up the scans behind it.
#94 The server's Oban job table is pruned so that finished jobs are kept for seven days.
#95 A metrics handler on the server crashed on a nil duration and was detached by the library, so the handler now guards against nil durations.
#97 A guard cancels the lone-worker alarm by holding the side key for 2 seconds, not by an on-screen button, because guards wear gloves and work in rain.
#98 After the pre-alarm the guard has 30 seconds to cancel before the lone-worker alarm goes to the supervisor.
#99 A guard cannot end a shift until the incoming guard's gatehouse tag scan has reached the server, because the site would otherwise sit empty between shifts.

Notes from c3:
#108 The checkpoint alert margin for guard rounds is 15 minutes, because most scans were arriving 9 to 13 minutes after expected and triggering false missed-checkpoint alerts.
#109 The boiler house and chemical store checkpoints keep the tighter 8-minute alert margin, because the developer wants to know at once if something is wrong there.
#110 Checkpoint timers pause while a guard has an incident open and resume from where they stopped when the incident is closed, because a guard busy with a broken window was alerted for everything else on the round.
#111 The console's site table sorts names with a numeric-aware collator, because plain string comparison put 'Hall 10' before 'Hall 2'.
#112 The console's site names come from the sites table, which is filled by the seed script.
#113 For an open-door finding the guard must take a photo of the open door before the app offers the step to confirm it closed, because otherwise the client says the door was never open.
#114 The handheld camera's shutter sound is turned off in the capture settings.
#115 Fire doors on the loading side send an immediate message to the factory's duty manager, while all other open doors are collected for the morning report.
#116 A door found open on a third consecutive night raises a flag to the client contact, because the client has a habit of leaving that door open.
#117 Door ids are strings, because two factories label their doors with letters.
#118 The monthly client report is produced as a PDF covering rounds done, checkpoints scanned and findings.
#119 The monthly client report lists every missed checkpoint individually with its reason, not as a total.
#120 Guards appear in the monthly client report only by badge number, never by name, because a client once went after one of the company's guards.
#121 The monthly client report is mailed to the client automatically on the 1st of each month.

Notes from c4:
#203 A migration that sorts before the migration creating its table makes the deploy fail with 'column does not exist', and giving it a later timestamp fixed it.
#204 After 20 minutes of waiting, the supervisor can release an outgoing guard held at the gate, after a phone call, and must type a reason.
#205 The incoming guard acknowledges each open incident separately, and the shift starts only when all are ticked, because the bulk 'accept all' button was clicked without reading.
#206 The console's generated API types folder is excluded from ESLint, because its unused variables were noise.
#207 In the console, the ESLint trailing-comma rule is turned off so that Prettier alone decides commas.
#208 The Node version used by CI is the current LTS pinned in .nvmrc.
#209 Faces detected in incident photos are blurred on the server before the photo is shown in the client view, because night-shift factory workers appear in them and the works council objects.
#210 Unblurred original incident photos are deleted after 30 days, and only the blurred copy remains.
#211 Only the area manager role may open the unblurred original incident photos, and each opening is logged with who and when.
#212 The upload endpoint's body limit is 20 MB for that route only, because the 8 MB default returned 413 on large photos.
#213 A checkpoint tag marked unreadable counts as visited only with a photo of the tag, because a forklift had damaged the compressor-room tag so the guard could not scan it.
#214 A guard may mark at most 2 checkpoint tags unreadable per round, because otherwise someone could do a whole round from a chair with old photos.
#215 A checkpoint tag still marked unreadable after two nights is put on the technicians' work list.

Notes from c5:
#316 The lone-worker alarm raises its pre-alarm on the handheld after three minutes without movement, because 90 seconds caused false alarms when guards sat writing notes. Until 2026-10-21: pre-alarm after 90 seconds without movement.
#317 The lone-worker alarm detection is suspended after a gatehouse scan and is armed again by the next scan at any other checkpoint, because guards sit for an hour watching screens in the gatehouse.
#318 The ProGuard rule strips verbose and debug log calls from release builds.
#319 Crash reports from release builds keep their stack traces only when the ProGuard mapping file is uploaded, which the release task does.
#320 The factory sends a list of who is expected each night, and a person not on it is logged on the handheld with a warning not to approach them alone.
#321 The cleaning firm's staff are entered on the night lists as a group with a headcount instead of names, because the firm never gives names and they change every week.
#322 Each night's list of expected people expires at 06:00, and after that the handheld shows none until a new list arrives, so yesterday's list never counts for tonight.
#323 Map tile caching is not added to the console, because the tile provider's terms on caching are not in the repo and must be checked first.
#324 Starting a guard round is blocked on a handheld below 35 percent battery, with a note to swap the device, because a handheld died mid-round at 3am.
#325 Below 15 percent battery the handheld holds the photo queue while scans and alarms keep sending, so the remaining charge goes to scans and alarms.
#326 The guard round and its checkpoint timers are kept on the server so that a replacement handheld continues the round where it stood, because otherwise a guard could restart the timers by swapping devices.

Notes from c6:
#327 The monthly client report is held as a draft until the area manager approves it, because it was once mailed automatically without anyone checking it and the client complained.
#328 The monthly client report must go out by the 5th of the month at the latest, and the area manager is reminded on the 3rd.
#329 Misses with the reason 'locked by client' appear in their own section of the monthly client report and are left out of the compliance percentage, because they were caused by the client's locked doors.
#330 The database dump runs on weekdays at 07:00 in the server's own time zone, using the cron schedule `0 7 * * 1-5`.
#331 An intrusion alarm from the factory panel must never send one guard alone at night; the guard waits for a second guard or the supervisor.
#332 A fire alarm from the factory panel sends the guard to the gatehouse to open the gate for the fire brigade, and never sends the guard to the alarm zone.
#333 The factory alarm panel feed is MQTT over TLS with one topic per zone, and the app subscribes to it with the Tortoise client.
#334 Only the supervisor can silence an intrusion alarm from the factory panel; the guard cannot.

# recess

recess/c1a: where lessons go when their usual room cannot be used
1. (c1) A lab lesson moves only to another lab; if none is free it stays unplaced and appears in the office's open list.
2. (c1) The replacement room is searched on the same floor first, then in the same building, then elsewhere.
3. (c1) Lessons of years 5 and 6 are never moved to the annex.

recess/c1b: how teachers report that they are ill through the app
1. (c1) After 6:45 the app takes no sick report for the same day and shows the office phone number instead.
2. (c1) No reason for the illness is asked for or stored.
3. (c1) A teacher's sick report counts for one day only and has to be made again if the illness goes on.

recess/c2a: how the solver treats teachers who do not work full time
1. (c2) A part-time teacher's day off is a hard constraint and never gets a lesson.
2. (c2) When no timetable can be found, the solver names the teachers whose days off block it.
3. (c2) Teachers under half time have at most two free periods between lessons per week.

recess/c2b: who is rostered to supervise the yard during breaks
1. (c2) Break duties are shared in proportion to contracted hours, not equally per person.
2. (c2) A duty goes only to someone who teaches directly before or after that break.
3. (c2) A trainee is never on duty alone, only beside a fully qualified teacher.

recess/c3a: whom the software proposes to stand in for an absent teacher
1. (c3) The teacher with the fewest cover lessons this term is proposed first.
2. (c1) A teacher in their first week back from illness is not proposed for any cover.
3. (c3) Teaching the same subject only breaks a tie between equal counts.
4. (c3) The weekly cap is two cover lessons.
5. (c3) Someone who has just taught four lessons in a row is not proposed for the next one.
A. (c1, replaced) A teacher who teaches that class anyway is proposed first.
B. (c1, replaced) Nobody gets more than three cover lessons a week.

recess/c3b: handling of parallel language groups drawn from several classes
1. (c3) Parallel groups are moved together or not at all.
2. (c3) If one group's teacher is absent, that group alone gets cover or supervised study in the library and is never merged into another group.
3. (c3) Parallel groups are never scheduled in the last period.

recess/c4a: what the screens in the entrance hall display
1. (c1) Teachers appear on the hall screens only by their three letter code.
2. (c4) Tomorrow's changes appear from 11:00.
3. (c4) A list too long for the screen is flipped in pages every 12 seconds and never scrolled.
4. (c4) Cancelled lessons are listed first, then room changes, then cover.
A. (c1, replaced) Tomorrow's changes appear from 13:00.

recess/c4b: arrangements while the oldest pupils sit their written finals
1. (c4) Teachers freed by the exams go onto the invigilation list first and are not proposed for cover.
2. (c4) Nobody invigilates an exam in their own subject.
3. (c4) PE goes outside or is cancelled while the gym is the exam hall, and is never moved into a classroom.

recess/c5a: telling families that their child's lesson is not happening
1. (c2) Only a cancelled first or last lesson of the day triggers a message.
2. (c5) Parents of years 5 to 10 get the message.
3. (c5) Nothing is sent between 20:00 and 6:30; such messages wait until 6:30.
4. (c5) A cancellation undone before its message has gone out sends nothing at all.
A. (c2, replaced) Only parents of years 5 to 8 get the message.

recess/c5b: the weekly loading of pupil data from the registry
1. (c5) The import changes only name, class and birthday and leaves everything set in the software.
2. (c5) A pupil missing from the file is greyed out for 30 days before being deleted.
3. (c5) If more than 20 pupils would disappear at once, the whole import is aborted and the admin told.

recess/c6a: the monthly figures on stand-in lessons sent for payment
1. (c3) A cover lesson does not count if the class was away, for instance on a trip.
2. (c6) Full-time teachers are paid only from the fourth cover lesson of a month, part-time teachers from the first.
3. (c6) A month once sent is frozen, and later corrections appear as separate lines in the next month's file.

recess/c6b: putting a changed timetable into effect during the term
1. (c6) A changed timetable starts only on a Monday, at least three school days after publishing.
2. (c6) Earlier versions stay viewable to staff only, never to pupils.
3. (c6) Cover already entered for dates after the switch is kept and listed for the office to redo.

Notes from c1:
#18 A lab lesson may only be moved to another lab; if no lab is free it stays unplaced and the office gets it in their list.
#19 When a lesson's room is closed, the replacement room should be the nearest free one: same floor first, then same building, because the little pupils cannot cross the yard in 5 minutes.
#20 After 6:45 the app must not accept a teacher's sick report for the same day; it shows the office phone number instead.
#21 The absence form must not ask for or store the reason why someone is ill, because the school is not allowed to store it.
#22 A teacher's sick report counts for one day only and expires at the end of that day, because otherwise people stayed marked absent for a week after they were back; if still ill they report again.
#25 The solver runs on Python 3.12, pinned in pyproject.toml.
#26 The hall screens show only the three-letter staff code of an absent teacher, never the full name, because pupils photograph the screens.

Notes from c2:
#38 Mrs Odell does not work on Fridays, so the timetable solver must never give her a lesson on a Friday.
#39 A teacher's day off is a hard constraint in the timetable solver: no lesson is ever placed on it, and when no solution exists the solver must name the teacher whose day off blocks it.
#40 Teachers with contracts below 50 percent get at most 2 free periods between lessons per week, because they complain that they sit around unpaid.
#41 Yard break duties are shared in proportion to contracted hours, not head count.
#42 A yard break duty is given only to a teacher who has a lesson right before or after that break.
#43 A trainee teacher is never alone on break duty and is always rostered with a second, fully qualified person.
#44 The Svelte duty table flickered when switching weeks because its keyed each block used the row index; keying it by duty id stops the flicker.
#45 The school year start date is configured in application.conf under the term.start key.
#47 The parent push about a cancelled lesson is sent only when that lesson is the first or last of the day, because a cancelled third period changes nothing at home.

Notes from c3:
#122 Cover proposals rank teachers by fewest cover lessons so far this term first, with same subject as the tie-breaker, and teaching the class no longer counts, because class teachers were being picked too often. Until 2026-07-30: a teacher who already teaches that class is proposed first, then a teacher with the same subject.
#123 The weekly cover cap is 2 lessons per teacher, not 3, because 3 was too many alongside their own lessons. Until 2026-07-30: no more than 3 cover lessons a week.
#124 A teacher with four consecutive lessons before a gap is skipped for cover and is not asked for a fifth.
#125 The French and Latin groups of 7a, 7b and 7c run in parallel and are linked as one band, so any move applies to all of them or is refused, because moving one group alone left the other behind.
#126 When the teacher of one group in a band is ill, only that group is affected: it gets a cover teacher or else supervised self study in the library, the rest of the band runs as normal, and the group is not merged into a sibling group, because Latin pupils in French is pointless.
#127 A band is never placed in the last period, because half of its pupils miss it for the school bus.
#128 The CI job caches pip downloads keyed on the solver's lock file, which cut its run time by about two minutes.
#129 The team does not use Jenkins, so the old Jenkinsfile and its mention in the readme were removed.
#130 Most of the CI job's time, about 6 of its 9 minutes, is spent on the browser tests.
#131 Payroll wants the cover hours at month end as one row per teacher with a total, counting only cover lessons where the class was actually present, not where the class was on a trip.
#132 The cover-hours export is at /export/cover and produces one file per calendar month.

Notes from c4:
#173 The hall screen's kiosk browser on the pi is started at boot by a systemd unit, because it was not set to start on boot and the screen went blank after a reboot.
#174 The hall screens show tomorrow's changes from 11:00 onward, because nobody reads them at 13:00 when the pupils have gone home on Wednesdays. Until 2026-08-21: from 13:00 onward.
#175 The pi installs security patches itself at night through unattended upgrades, and no other updates.
#176 When the hall board's changes do not fit on one screen, the board flips pages every 12 seconds and never scrolls, because paging is too slow during flu season.
#177 The hall board lists cancelled lessons first, then room changes, then cover, sorted by class within each block.
#178 The project indents with tabs, and both the editorconfig and prettier are set to tabs.
#179 The year 12 written exams start in May.
#180 During the exam period, teachers freed from the normal lessons of the years sitting exams go first on the invigilation list and are not placed into cover.
#181 A teacher never invigilates an exam in their own subject, enforced as a hard filter on the invigilation list.
#182 The gym is the exam hall, so on exam days PE lessons go outside or are cancelled and are never moved to a classroom.
#183 During the exam period PE is flagged outdoors, and cancelled if the office marks the yard unusable.
#184 The dev server for the Svelte pages runs on port 5173, and the Kotlin server runs on port 8080.

Notes from c5:
#216 Parent push notifications about lesson cancellations are not sent between 20:00 and 06:30; a cancellation confirmed in that window is held and sent at 06:30, because parents were angry about phones buzzing at 22:00. Until 2026-09-05: sent as soon as the office confirms the cancellation.
#217 The queue test was flaky because it used the real clock, and it is given a fixed clock instead.
#218 The head wants parents of pupils in years 5 to 10 included in the parent push notifications.
#219 If the office undoes a lesson cancellation before 06:30, no parent message is sent at all, neither the cancellation nor a retraction, and not two messages.
#220 The server's Docker image is built in two stages so that Gradle and its cache stay out of the final image, which brings the image from 1.4 GB to about 300 MB.
#221 The server's Docker build excludes node_modules and build folders through a .dockerignore file.
#222 The server's Docker image uses Temurin 21, runtime only.
#223 The registry sends a new class-list CSV every Monday.
#224 The class-list import updates only the name, class and birthday of each pupil and leaves everything set in the app untouched, because the import previously replaced whole pupil records and wiped everyone's language group.
#225 A pupil missing from the registry CSV is not deleted but marked inactive and greyed out, and removed only after 30 days of absence from the file, because the registry drops children by mistake.
#226 The class-list import aborts as a whole, writing nothing and emailing the admin account, when more than 20 pupils would disappear at once.
#227 The registry's class-list CSV is Latin-1 encoded, and the import reads it with that encoding, because umlauts were broken otherwise.

Notes from c6:
#301 Payroll pays full-time teachers for cover lessons only from the fourth lesson in a month, because the first three are already in their contract.
#302 Part-time teachers are paid for cover from their first cover lesson in a month, not from the fourth.
#303 The trailing-comma rule is turned off in the ktlint config, because the linter had been requiring a trailing comma everywhere.
#304 Once a month's cover export has been sent, that month is frozen, and late corrections appear as their own line in the next month's file.
#305 The February test failed only on the developer's machine because it built the month end from the local time zone, so it now uses the school's time zone.
#306 Timetable changes only ever start on a Monday and at least three school days after publishing, because a change published on a Wednesday went live instantly and caused chaos.
#307 Old timetable versions stay viewable read-only for staff only, not for pupils, because teachers argue about what was before and pupils would follow the wrong one.
#308 Cover already entered for dates after a timetable switch must not vanish, so it is kept and listed for the office to reassign.

# umbrella

umbrella/c1a: how money found inside a handed-in item is recorded at intake
1. (c1) Cash is counted and entered per note and coin denomination, not as a typed total.
2. (c1) Above 50 euro a second clerk, with a different login from the one who counted, has to confirm the count.
3. (c1) The cash is not shelved with the item but goes into the safe in a sealed bag whose number is on the record.

umbrella/c2a: which storage place a newly registered find is given
1. (c2) Racks are assigned by the week of hand-in, one rack per week, not by category.
2. (c2) Bikes, prams and suitcases go to the cellar and never onto a rack.
3. (c2) A freed rack slot is not reused until the whole rack is empty.

umbrella/c2b: how bunches of keys are registered and kept
1. (c2) A key record needs the number of keys and a photo of the whole bunch.
2. (c2) The photo of keys is never shown outside the office, since a key could be copied from it.
3. (c2) Keys are stored in the key cabinet under a hook number, not on a weekly rack.

umbrella/c3a: which finds are proposed to a clerk for a loss report
1. (c3) Only finds dated from five days before the reported loss onwards are proposed.
2. (c1) The clerk who took the loss report never picks the match; a colleague does.
3. (c3) At most ten ranked candidates are shown, with no way to show more.
A. (c1, replaced) Only finds dated from two days before the reported loss onwards are proposed.

umbrella/c3b: what is done with mobile phones that are handed in
1. (c3) A phone is left switched on and kept charged for 48 hours, and switched off after that.
2. (c3) A clerk answers the phone if it rings.
3. (c3) A phone is never unlocked or looked through, even if it has no code.

umbrella/c4a: how a person proves a thing is theirs before getting it
1. (c4) Only the type of the ID document is recorded, never its number.
2. (c4) If the lost item contains the person's ID, the photo on it is enough and the clerk ticks that.
3. (c2) The person has to describe one detail of the item that is not on the public list.
A. (c2, replaced) The clerk types in the person's ID document, including its number, before handing the item over.

umbrella/c4b: the handling of a finder who asks for a reward
1. (c4) The owner gets the finder's name and phone only after the finder agreed in writing; otherwise the reward passes through the office.
2. (c4) City and transport staff who found the item on duty get no reward.
3. (c4) No reward can be claimed for an item worth less than 10 euro.

umbrella/c5a: how long unclaimed things are held by the office
1. (c1) The usual holding period is six months counted from the day of hand-in.
2. (c5) Umbrellas and gloves are held for six weeks only.
3. (c5) Items worth more than 500 euro are held for three years.
4. (c5) A changed period applies only to new items; existing records keep their date.
A. (c1, replaced) Umbrellas and gloves are held for three months.

umbrella/c5b: what is printed on the tag stuck to a stored thing
1. (c5) The label does not say what the thing is, so that passers-by cannot read it.
2. (c5) The label carries the number in large type, the hand-in date, the rack place and a barcode.
3. (c5) Any reprinted label is marked COPY.

umbrella/c5c: where handed-in official documents and cards end up
1. (c5) Unclaimed identity documents are sent to the issuing office after two weeks.
2. (c5) Foreign documents go to the consulate at once, without the two week wait.
3. (c5) Bank cards are never sent on; they are cut up after three days and this is noted.

umbrella/c6a: how large deliveries of mixed things get entered at the office
1. (c3) Towels and swimwear are not registered one by one, only counted on the batch.
2. (c6) A batch stays open until a physical count of the things matches the number of rows.
3. (c6) Wallets and phones found in a sack get the full intake form, not a batch row.

umbrella/c6b: what members of the public can look up online about finds
1. (c6) The public list shows only category, colour and week, not the place or exact date.
2. (c6) A find appears publicly only after seven days.
3. (c6) Money and jewellery never appear on the public list.

Notes from c1:
#58 The intake form counts cash per banknote and coin instead of taking a single total, because there was a dispute over an amount.
#59 Found cash above 50 euro must be confirmed by a second clerk before its record leaves draft.
#60 Found cash is never kept on the shelf with the wallet; it goes into the safe in a sealed bag, and the bag number is recorded on the record.
#61 The clerk who took a loss report may not pick or confirm a matching found item; a colleague must do it.

Notes from c2:
#64 A found item's rack is assigned by the week it was handed in, not by category, so clearing out a week means emptying its rack.
#65 Bikes, prams and suitcases are stored in the cellar and never get a rack.
#66 A freed rack slot is not reused until every slot on that rack is empty, because two phones were once mixed up.
#67 The rack slot lookup and the write run in one database transaction so that two counters cannot be given the same slot, and the developer chose to keep it.
#68 The database tests reuse one shared database container instead of starting a fresh one each time, so they run in about two seconds.
#69 About 20 keys a day are handed in to the lost-and-found counter.
#70 Key records carry the number of keys on the ring and a photo of the whole bunch.
#71 The photo of a key bunch must never be shown outside the office, because someone could copy a key from it.
#72 Keys are stored by hook number in the key cabinet and do not follow the week-based rack rule.
#73 Handing an item back requires the claimant's ID document type and number to be typed in.
#74 When an item is handed back, the person describes one detail of the item that is not on the public list, and it is recorded as a free-text note.
#75 The team calls handing an item back a return, so the dialog is named ReturnDialog.

Notes from c3:
#149 MatchServiceTest fixes its clock to the office's time zone because the CI machine runs in UTC.
#150 Loss report match candidates are limited to found items dated from five days before the reported loss date, because a woman reported her bag with the wrong week. Until 2026-08-14: found items dated from two days before the reported loss date.
#151 Loss report match lists show at most ten ranked candidates with no button to expand them, and clerks are told to add details to the report if the item is not among them, because clerks said the list was 80 long for black bags.
#152 The match score weighs colour most, then brand, then how close the find date is.
#153 The match score weights are kept in application.yaml under matching.weights, not hardcoded.
#154 The date picker's week starts on Monday, not Sunday.
#155 Found phones are left switched on and charged for 48 hours so that their owners can call them.
#156 If a found phone rings during its 48 hours, the clerk answers the call, and after 48 hours the phone is switched off.
#157 Found phones are never unlocked or looked through, even when they have no code.
#158 Each sack from the swimming baths gets one batch number, and its sender and date are entered once per sack, because registering 60 items one by one took the whole morning.
#159 Towels and swimwear from the swimming baths are not registered as items; the batch records only a count of them.

Notes from c4:
#335 When an item is handed back, the claimant can be identified by the photo of an ID document inside the lost item, which the clerk ticks instead of entering a number.
#336 Tourists who come to claim a lost wallet often have no identity documents, because the wallet itself is the lost item.
#337 When an item is handed back, the ID number is no longer asked for or stored, only the document type, as the data protection officer requires.
#338 The migration that removes the ID number is named V32, because V31 is already on main.
#339 The migration that drops the ID numbers cannot be undone, because the numbers are gone once it has run.
#340 The officer does not want the ID numbers kept anywhere.
#341 When the finder ticked the wants-reward box, the owner gets the finder's name and phone only after the finder has agreed in writing; otherwise the reward is passed through the office.
#342 Staff of the city or the transport firm get no finder's reward for items they found on duty.
#343 Items valued under 10 euro get no finder's reward claim, because it is not worth the paperwork.
#344 The estimated value field is in the first intake step beside the category, because nobody saw it in the second step.

Notes from c5:
#345 Server startup took 40 seconds because the migration check scanned every table, and limiting it to unapplied migrations brought startup to about seven seconds.
#346 The connection pool was exhausted at night because a report query never closed its stream, and the query is now wrapped so the connection is released.
#347 The connection pool settings include a leak warning so that connection leaks show up sooner.
#348 Found items with an estimated value above 500 euro are held for three years from hand-in, as legal wrote.
#349 Found umbrellas and gloves are held for six weeks from hand-in, since three months was too long. Until 2026-11-04: held for only three months from hand-in.
#350 The new holding periods apply only to items handed in from now on, and existing records keep their stored dates because people were already told them.
#351 The found-item label printer takes 57 mm rolls, and the label script's font overflowed them for six-digit numbers, so the font was reduced by two points.
#352 Found-item labels must not show the item's description or category, because cleaners and visitors walk past and read it.
#353 Found-item labels show the number in large type, the hand-in date, the rack place and a barcode of the number.
#354 Every print of a found-item label after the first is marked COPY, based on a print count on the record, because two identical labels were once put on two bags.
#355 The label script needs Python 3.11 or newer, because it reads its settings with tomllib.
#356 Passports and ID cards handed in are not kept on the shelf but go to the office that issued them after two weeks unclaimed.
#357 Foreign passports and ID cards go to the consulate on the day they are registered, with no two-week wait.
#358 Found bank cards are never sent anywhere and are cut up after 3 days, with the clerk's confirmation logged on the record.

Notes from c6:
#375 Each row of a batch intake is saved to the server as it is entered, and a batch stays open until a physical count of the items on the rack equals its number of rows.
#376 Wallets and phones found in a sack do not go through the batch intake; the clerk fills in the full intake form for them.
#377 The Kotlin version is pinned to 2.1 in the build file, and nothing in the code depends on a newer Kotlin version.
#378 The older of the two health check routes is kept from before a rename and nothing in the repository calls it; it may be removed once the monitoring has been checked.
#379 The public search page of finds shows only category, colour and hand-in week, never the place found or the exact date.
#380 Finds appear on the public search page only from their eighth day, so that the owner who walks in has a head start over chancers.
#381 Cash and jewellery are never shown on the public search page.
