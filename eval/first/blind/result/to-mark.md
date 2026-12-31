
# duskwing

duskwing/c1a: which date and timezone a recording is filed under
1. (c1) A survey night runs from noon to noon and carries the date of the evening it began.
2. (c1) Whether times are UTC or local is read from the detector's config file.
3. (c1) A card without a config file is not processed at all until the volunteer says which time it used.

duskwing/c1b: copying recordings off the detectors' memory cards
1. (c1) The volunteer is told a card may be wiped only once two copies exist, on the laptop and the group drive.
2. (c1) The software never deletes from a card; volunteers format it in the detector, not on the laptop.
3. (c1) A file already imported is skipped by checksum, not name, and the volunteer is told when it was first imported.

duskwing/c2a: noticing and repairing a detector whose clock was wrong
1. (c2) A deployment is flagged if any bat call is more than an hour before sunset or after sunrise.
2. (c2) It is corrected only from a real switch-off time the volunteer noted, shifting every file by the difference, never by guessing.
3. (c2) A flagged deployment with no noted time counts only as species present, never in activity figures.

duskwing/c2b: getting rid of recordings that hold no bats
1. (c2) Noise files are moved aside and kept for 12 months, not deleted.
2. (c2) Every 50th rejected file goes to the review queue for a person to check.
3. (c2) The line for what counts as noise is energy above 14 kHz, because some social calls are low.

duskwing/c3a: the form for counting bats as they leave a roost
1. (c3) Bats going back in are recorded separately and the total is out minus in.
2. (c3) The time of the first emergence is required, or a 'none seen' tick, and a zero is kept as a result.
3. (c3) When several people count one roost on one night the highest count is used, not the sum.

duskwing/c3b: keeping track of permission to survey on private land
1. (c3) A permission with no end date runs out on the next 31 March.
2. (c3) When permission lapses the site's location disappears from the volunteers' view.
3. (c3) The coordinator is told 30 days before it ends and nothing is ever sent to the landowner.

duskwing/c4a: when the classifier's species label is trusted without a human
1. (c1) A species label needs at least three calls in the file that agree.
2. (c4) Common and soprano pipistrelle pass at a score of 0.65, everything else needs 0.8.
3. (c4) Barbastelle and Nathusius' pipistrelle go to a person whatever the score.
A. (c1, replaced) Any file scoring under 0.8 goes to the review queue, whatever the species.

duskwing/c4b: what happens when people reviewing recordings give their verdicts
1. (c4) If two reviewers disagree the record is published only to genus.
2. (c4) A reviewer cannot see earlier verdicts until they have given their own.
3. (c4) The county bat recorder's verdict overrides everyone else's.

duskwing/c5a: how precisely and how soon records appear on the public map
1. (c2) Roosts are never placed on the public map; only the number of roosts in each parish is shown.
2. (c5) Ordinary records are shown as 1 km squares, but horseshoes and barbastelle only as 10 km squares.
3. (c5) Nothing appears publicly until 60 days after the survey night.
A. (c2, replaced) Every species is shown to the public in 1 km squares.

duskwing/c5b: turning individual calls into a measure of bat activity
1. (c5) Noctule and Leisler's passes end after 5 seconds of silence, other species after 2.
2. (c1) Two species in one recording count as one pass each.
3. (c5) A pass carries over into the next file only if that file starts less than a second after the last one ends.
A. (c1, replaced) A gap of more than 2 seconds ends a pass for every species.

duskwing/c6a: leaving out survey nights because of the weather
1. (c6) A night is unsuitable with more than 2 mm of rain before midnight, under 8 degrees at sunset, or mean wind over 5 m/s.
2. (c6) A night with no weather data is kept and counted in a footnote.
3. (c6) A site whose nights were all unsuitable still counts as surveyed that year.

duskwing/c6b: how the yearly report judges whether a species is changing
1. (c3) Only sites surveyed in at least three of the years are used.
2. (c3) The median per site is used, not the mean.
3. (c6) No arrows or words such as declining are used for a species until it has five years of data.
4. (c6) Only nights from 1 June to 15 August are compared.

Notes from c1:
#55 A night of recordings runs from noon to noon and takes the date of the evening it started.
#56 Recording filename times are either UTC or local depending on the volunteer, and the detector config states which.
#57 When a card has no config file, the timezone is not guessed; the whole card is parked and the volunteer is asked.
#58 Someone formatted an SD card after a half-finished copy, and three nights of recordings were lost.
#59 The SD card importer verifies every file by checksum and tells the volunteer a card can be wiped only once there are two matching copies, on the laptop and on the group drive.
#60 The software never deletes files from an SD card; volunteers format the card in the detector, not on the laptop.
#61 The same SD card is sometimes imported twice.
#62 Duplicate cards are detected by file checksum rather than file name, because detectors reuse file names after a reset.
#64 A species must never be claimed from a single call; it needs at least 3 agreeing calls in the file, otherwise the file is marked 'bat, unidentified'.
#65 The roughly 200 MB classifier model file was committed directly into git, and moving it to git LFS was put off because that rewrites history.
#66 Classification is by far the slowest step of a run, taking about 80% of the run time.
#67 Bat activity is measured in passes, not in files, because one chatty bat can produce 40 files.

Notes from c2:
#224 Bat deployments are never corrected by guessing; if a card has bat calls more than an hour before sunset or after sunrise, the whole deployment is flagged.
#225 A flagged bat deployment is repaired only if the volunteer wrote down a real time when they switched the detector off, and then every file is shifted by that difference; otherwise it counts only as species present and never in activity figures.
#226 Sunset times are computed with the astral package from latitude and longitude, so no internet call is needed.
#227 Noise files are moved to a noise folder and kept for 12 months, never deleted.
#228 One in every 50 rejected noise files is kept in the review queue so a person can check that the filter is not discarding bat calls.
#229 The noise filter's line is set at 14 kHz because some noctule social calls sit around 18 kHz and social calls are low.
#230 The progress bar library is tqdm, which is already listed in the requirements.
#232 Exact record points are visible only to logged-in coordinators.
#233 Roost records never appear on the public map, not even as a square; the public sees only a count of roosts per parish.

Notes from c3:
#254 The emergence count form records bats going back in as a separate count, and the total is bats out minus bats in.
#255 The emergence count form must not be submitted without the time the first bat came out, because the county recorder looks at that time.
#256 When no bats come out, the observer ticks "none seen" on the emergence count form instead of giving a time, because a zero is a real result.
#257 When two people count the same roost on one night, the nightly figure is the higher of their counts, not the sum.
#258 The emergence count form is plain HTML with a little vanilla JavaScript and avoids a date picker component, so it works on fairly old browsers, including old Android phones.
#259 A site with no landowner permission end date lapses on the next 31 March, because tenancies change over then.
#260 When a site's permission lapses, its coordinates are hidden from volunteers rather than just warned about, because volunteers ignore warnings.
#261 The coordinator is told 30 days before a site's permission ends, and the software never emails the landowner, because the team does not want software emailing farmers.
#262 The yearly bat trend report uses only sites surveyed in at least three of the years, because new sites would make it look like a boom.
#263 The yearly bat trend report uses the median per site rather than the mean, because one night next to a roost ruins a mean.

Notes from c4:
#294 The bat review page was slow because it rendered all 600 spectrograms at once, so spectrograms now load as the reviewer scrolls.
#295 Bat call playback in the review tool defaults to ten times slower, with a toggle, because ultrasound cannot be heard at normal speed.
#296 Common pipistrelle and soprano pipistrelle identifications pass automatically at a classifier score of 0.65, because common pipistrelle is always right at 0.7, and all other species still need 0.8. Until 2026-11-15: a classifier score under 0.8 goes to review for every species.
#297 Barbastelle and Nathusius' pipistrelle identifications always go to a person for review, whatever the classifier score.
#298 The classifier worker kept every decoded waveform until the batch ended, and releasing each one after classification keeps its memory around 400 MB.
#299 When two reviewers give conflicting verdicts on a bat recording, the record is published only at genus level and both opinions are kept, and reviewers are not locked out of files.
#300 Spectrograms were upside down in Firefox because a CSS transform flipped the canvas and Firefox applied it twice.
#301 Reviewer keyboard shortcuts stopped working after lazy loading because the key handler was attached before the rows existed, so it is now attached to the page container.
#302 The bat review app is at version 0.9, tagged v0.9 and pushed to the remote.

Notes from c5:
#341 The GitHub Actions CI has no ffmpeg installed, and the audio test calls ffmpeg, so CI needs an install step for it.
#342 Horseshoe bat species and barbastelle appear on the public map only as 10 km squares, while all other species stay at 1 km squares, because a small square can give away the place of a rare species. Until 2026-12-05: all public map records only as 1 km squares.
#343 Public bat records appear only 60 days after the survey night, so nobody can go looking for the bats while they are there.
#344 A pass of noctule or Leisler's bat ends only after more than 5 seconds of silence from that species, while other species keep 2 seconds, because noctules often leave more than 2 seconds between calls and one bat flying over was becoming several passes. Until 2026-12-05: a pass of every species ends after more than 2 seconds of silence from that species.
#345 The detector splits its recordings into separate files at each minute boundary.
#346 A bat pass continues from one file into the next only when the next file starts less than a second after the previous one ends, because otherwise the detector was off.

Notes from c6:
#372 The committee reads the apparent 2024 drop in the bat trend draft as the effect of the wettest June on record, not a real crash.
#373 A bat survey night is unsuitable for the trend report when rain exceeds 2 mm between sunset and midnight or the temperature is under 8 degrees at sunset.
#374 A bat survey night is also unsuitable for the trend report when the mean wind exceeds 5 m/s.
#375 The weather values for the bat trend come from an hourly file dropped into data/met/, matched to each site's nearest point.
#376 Bat survey nights with no weather data stay in the trend, and the report footnote states how many there were.
#377 A bat site whose nights are all excluded as unsuitable still counts as surveyed that year toward the three-year minimum.
#378 The report tests are run with pytest tests/report -q and take about twenty seconds.
#379 The Makefile has a test-report target that runs the report tests.
#380 The bat trend report shows no arrows or words such as declining for a species until it has 5 years of data; before that it shows only the numbers.
#381 The bat trend compares the same dates each year because last year's data had far more September surveys than other years.
#382 The bat trend uses only nights from 1 June to 15 August.

# gansey

gansey/c1a: how stitch counts are worked out across the different garment sizes
1. (c1) The bust stitch count is always rounded up, never to the nearest stitch.
2. (c1) The upper arm is graded from its own measurement table and never as a share of the bust.

gansey/c1b: how knitting charts and their keys are drawn
1. (c1) A purl stitch is drawn as a short dash, not a dot, because dots vanish on cheap printers.
2. (c1) A symbol used fewer than 3 times in a chart is also written out in words beside its row.
3. (c1) The legend is ordered by first appearance, reading the chart from its bottom right corner.

gansey/c2a: how row by row written instructions are worded and counted
1. (c2) A repeat is written with the number of times for each size, never as 'repeat to end'.
2. (c2) A size that works a repeat zero times shows a dash instead of a 0.
3. (c2) The stitch count is printed after rows where it changes and on every 20th row.

gansey/c2b: how a large chart is fitted onto printed PDF pages
1. (c2) A chart square is never printed smaller than 4 mm; a larger chart goes onto more pages.
2. (c2) A split chart shows the last 2 stitches of one page again in grey at the start of the next.
3. (c2) Every page of a split chart has row numbers on both sides.

gansey/c3a: what happens when a stitch pattern does not divide into a size
1. (c1) The pattern repeat is always centred on the front, so no half motif sits mid-chest.
2. (c3) The graded stitch count is kept and the spare stitches go into equal reverse stocking stitch side panels.
3. (c3) A side panel is never under 3 stitches; one repeat is dropped instead and the panels take the rest.
A. (c1, replaced) A size that does not divide is moved up to the next whole repeat.

gansey/c3b: entering and changing the gauge a pattern is built on
1. (c3) Only gauge from a washed and blocked swatch is accepted, and this must be ticked.
2. (c3) Uncharted sections below the underarm are given as a length to reach, never as a row count.
3. (c3) Changing the gauge of a graded pattern makes a new draft and leaves the graded one untouched.

gansey/c4a: how much yarn a pattern tells the knitter to buy
1. (c2) Skeins are worked out and rounded up for each colour separately, never for the colours added together.
2. (c4) The safety margin is 10 percent for a single colour design and 20 percent for each contrast colour.
3. (c4) An extra 20 g for the swatch is added to the main colour only.
A. (c2, replaced) A safety margin of 15 percent is put on top of the estimate.

gansey/c4b: warnings about long strands of yarn carried behind colourwork
1. (c4) A float over 5 stitches is flagged, but in fingering weight up to 7 is allowed.
2. (c4) Floats are only flagged; the software never moves colours or adds catches itself.
3. (c4) In work knit in the round a float is counted across the join into the next round.

gansey/c5a: what happens with the reports that test knitters send in
1. (c5) A report counts as finished only once it has measurements taken after washing.
2. (c5) A size with no finished report is badged untested in the editor but not in the PDF.
3. (c5) A report only makes a note for the designer and never changes the pattern.
4. (c5) Testers see each other only by initials.

gansey/c5b: how measurements and tool sizes appear for metric and imperial knitters
1. (c3) Patterns are stored in centimetres only and inches are worked out on export.
2. (c3) Inches are rounded to the nearest quarter inch, but chest sizes to the whole inch.
3. (c5) Centimetres and inches go into two separate files and are never printed side by side.
4. (c5) Needle sizes give mm first with the US number in brackets, or mm alone if no US size exists.

gansey/c6a: what happens when a mistake is found in a pattern already sold
1. (c4) Each corrected version of a pattern gets a different coloured band on its cover.
2. (c4) Earlier versions stay downloadable for people who are halfway through.
3. (c6) Buyers are emailed only when stitch counts or a chart changed, not for typos.
4. (c6) A page at the end lists each correction with its page number and the sizes affected.
A. (c4, replaced) Everyone who bought the pattern is emailed about a correction.

gansey/c6b: how sleeve shaping is spaced from the underarm to the cuff
1. (c6) Uneven decrease spacing puts the shorter gaps at the top of the sleeve and the longer ones lower.
2. (c6) The last decrease is at least 5 cm before the cuff.
3. (c6) A decrease falling on a cable crossing round is moved to the round before.

Notes from c1:
#114 The dev server's file watcher ignores the web/dist build output folder, because watching it made the server restart in a loop on every save.
#115 The grader always rounds the bust stitch count up to the next whole stitch, never to the nearest, because people write about tight jumpers and nobody has complained about a bit of room (from grade.py)
#116 numpy is installed through a second requirements file that requirements.txt includes, and is not listed directly in requirements.txt.
#117 The upper arm is graded from its own column in the body table and never from the bust, because taking it as a fixed fraction of the bust made the upper arm on 4xl come out at 62cm.
#118 The reformat commit of grade.py is listed in .git-blame-ignore-revs, so git blame skips it once git is pointed at that file.
#119 The reportlab pin was moved to the next patch release because the version previously pinned was yanked from the package index.
#120 The cable repeat is 12 stitches.
#121 The cable repeat is always centred on the front, so that no half cable ever sits in the middle of the chest.
#123 Request logs were printed twice because the handler was attached both to the root logger and to the app logger, so the app logger's copy was removed.
#124 Purl stitches are drawn as a short dash in the chart editor and export, not as a dot, because dots disappear when people print on cheap inkjet printers (from symbols.ts)
#125 The chart legend lists only the symbols used in that chart, in the order they are met reading from the bottom right, the same way the chart is knitted.
#126 Any chart symbol used fewer than 3 times is also written out in words next to its row, because people miss the odd ones.
#127 The TypeScript check was slow because it also type-checked the dist build output, and excluding dist cuts its run time to about a third.

Notes from c2:
#158 Written pattern instructions give the repeat count for every size in brackets, like 6 (7, 8) times, instead of 'to end', because testers get lost with 'to end' when side stitches follow.
#159 A repeat count of zero is printed as a dash in the bracket list for that size, because a 0 looks like a typo and testers email the developer.
#160 The stitch count at the end of rows is printed only on rows where the count changes and on every 20th row, so testers can check their own work.
#162 Chart squares in the PDF export are never smaller than 4mm, and a chart that does not fit at 4mm is split onto more pages.
#163 Page breaks in the exported chart only ever fall between repeats.
#164 The first page after a chart page break starts with the last 2 stitches of the previous page repeated in grey, so the knitter can find their place.
#165 Row numbers appear on both sides of every page of the chart export, because the developer dislikes flipping back to find their place.

Notes from c3:
#234 The CI runner image no longer ships the DejaVu font, so the PDF exporter uses a font bundled in the repo.
#235 The readme CI badge shows the build status of the main branch.
#236 The front of a pattern keeps its graded stitch count, and spare stitches go into reverse stocking stitch panels at the sides of the centred honeycomb, equal in width on both sides, because moving the front up to the next whole repeat made size M 11cm too big on the 24 stitch honeycomb repeat. Until 2026-09-28: size M front was 108 stitches, rounded up to the next whole cable repeat.
#237 A side panel under 3 stitches is not a panel, so one repeat is dropped and the panels take the slack.
#238 The gauge form accepts only washed and blocked gauge, with a required tickbox confirming it, because superwash yarn grows a lot.
#239 The docker image is about 600 MB, since unused TeX packages were removed and a smaller base image is used.
#240 Plain body and sleeve sections below the underarm are written as 'work until it measures x cm', never as a row count, because everyone's row gauge is different; charted sections stay in rows.
#241 Pattern files store lengths in centimetres only, and inches are worked out on export (from units.py)
#242 On export, inch values are rounded to the nearest quarter inch, except chest sizes, which go to the whole inch because American testers pick their size by chest (from units.py)
#243 Changing the gauge of a finished pattern creates a new draft, and the graded version stays as it was.

Notes from c4:
#244 In colourwork, stranding uses more yarn behind the work than the area-based yarn estimate allows for, which is why contrast colours ran short on the fair isle cardigan.
#245 Yarn estimates add 10% for single-colour patterns and 20% on each contrast colour in colourwork, because a flat 15% was wrong both ways. Until 2026-10-09: 15% added to each colour's estimate.
#246 The project's Python virtualenv is at .venv, and the VS Code workspace interpreter points to it.
#247 The main colour gets an extra 20 g of yarn for the swatch before rounding to whole skeins, and no other colour gets it.
#248 The grader is about 640 lines long, a third of which is the body tables.
#249 The long-float check flags a run of one colour longer than 5 stitches, or longer than 7 stitches for fingering weight yarn.
#250 The long-float check only flags long runs and never moves colours, because the developer places the catches themselves.
#251 The long-float check counts a strand across the join between rounds when the piece is knit in the round, because the strand carries across the join.
#252 The .tex LaTeX template files are on the formatter's ignore list, because the editor kept reformatting them and breaking them.

Notes from c5:
#270 Project files saved before the upper arm column existed lack that key, so JSON schema validation fails on them, and a migration fills it from the body table on load.
#271 A test knitter report is linked to the size they knitted and counts as finished only once it includes measurements taken after washing.
#272 A size with no finished test report shows an untested badge in the pattern editor only, never in the PDF, because buyers do not need it.
#273 A test knitter report only ever makes a note for the developer on the relevant section and never changes the pattern text.
#274 The dev database is about 300 MB mostly because of rendered PDF previews kept as blobs, which a clear command removes and which are rebuilt on demand.
#275 Testers see only each other's initials in the report thread, while the developer still sees full names.
#276 pytest's testpaths is set so it only collects tests from the tests folder, because the old scripts folder made it fail.
#277 The pattern PDF export writes two separate files, one all in centimetres and one all in inches, because printing both units side by side on every line was unreadable.
#278 Needle sizes in the pattern are printed in millimetres first with the US size in brackets, and in millimetres alone where there is no US size.
#279 The pattern export command takes a --units flag that writes one unit file or both.

Notes from c6:
#347 The project moved from Node 18 to the current LTS release in the version file, CI and the Docker image, because Node 18 produced warnings everywhere.
#348 The republish step emails buyers of a corrected pattern only when stitch counts or a chart changed, and typo-only fixes go into the new file without an email, because typo fixes had mailed 400 people and several were cross. Until 2026-12-05: every correction of a published pattern emails everyone who bought it.
#349 The PDF export worker once ran out of disk space in the temp folder, so it cleans up the temp files after each export.
#350 The PDF export job in the worker times out after two minutes and is then marked failed.
#351 The pattern PDF ends with an errata page, built from the correction entries, that lists each fix with its page number and the sizes it affects, so buyers can see what changed.
#352 The lockfile is kept in git so that CI and the developer's machine install the same package versions.
#353 The clamp helper used by shaping.py lives in utils, so the shaping engine does not import from the editor API or web layer.
#354 A sleeve decrease that falls on a cable crossing round is shifted one round earlier, and the developer wants no round to be shifted in addition to a shift on that same round (from shaping.py)

# pennant

pennant/c1a: who gets a flag that is rolled out to a percentage
1. (c1) The percentage is bucketed on the account id, never on the user id.
2. (c1) A request without an account always gets the flag off.
3. (c1) Lowering and then raising a percentage gives back the same accounts.
4. (c1) Each flag has its own seed unless two flags are linked on purpose.

pennant/c1b: what a new flag may be called
1. (c1) A flag name is team.thing in lower case with a dot between.
2. (c1) The team part must be a team that exists.
3. (c1) A name is never used again, even after its flag is gone.

pennant/c2a: switching a flag off in an emergency and back on
1. (c2) A killed flag is off for every account except the own staff account.
2. (c2) A flag cannot be edited while it is killed.
3. (c2) Turning a killed flag back on needs a second person, who types a reason.

pennant/c2b: what the history of flag changes records and for how long
1. (c2) Each entry holds the whole definition before and after as JSON, not a diff.
2. (c2) Entries are kept for 400 days.
3. (c2) A change made with an API token also names the person who created the token.

pennant/c3a: what the SDK does when it cannot reach the server
1. (c1) Starting the SDK never blocks for more than 200 ms; it reads a disk cache.
2. (c3) The cached values never expire and are served as long as the server is unreachable.
3. (c3) A flag that has had the kill switch used returns off once the cache is over an hour old.
4. (c3) The stale cache warning is logged once an hour per process.
A. (c1, replaced) A cache older than 24 hours is ignored and the code default is used.

pennant/c3b: finding flags that have outlived their purpose
1. (c3) A flag at 100 percent with no change for 45 days counts as stale.
2. (c3) Its owner gets a mail about it weekly on Monday.
3. (c3) From the fourth mail on, the whole team of the owner is copied in.
4. (c3) Flags tagged permanent are left off the list unless their owner has left.

pennant/c4a: removing a flag and what old clients get afterwards
1. (c4) A flag cannot be deleted if it was evaluated in the last 35 days.
2. (c4) Only production evaluations count towards blocking a deletion.
3. (c2) Deleting archives the flag, and SDKs keep getting the last value served, not the code default.
A. (c2, replaced) A flag cannot be deleted if it was evaluated in the last 7 days.

pennant/c4b: changes to a flag that are set to happen later
1. (c4) Times are entered and shown in Dublin head office time, whatever zone the user is in.
2. (c4) A pending change is cancelled, and its creator told, if the flag was edited after scheduling.
3. (c4) Nothing scheduled runs from Friday 15:00 until Monday.

pennant/c5a: copying a flag from one environment to another
1. (c3) Promotion copies the targeting but never the percentage; the target keeps its own.
2. (c5) Segments are not copied; the target environment's segment of the same name is used.
3. (c5) Promotion is refused if the target lacks a segment the flag refers to.
A. (c3, replaced) The segments a flag uses are copied along with it.

pennant/c5b: how the targeting conditions on a flag are matched
1. (c5) When several conditions match, one that serves off wins wherever it is in the list.
2. (c5) A flag that refers to an empty segment is off for everyone.
3. (c5) An email domain must match exactly, without subdomains.

pennant/c6a: how SDKs report which flags were checked
1. (c4) Checks are sent as counts per flag and value, every 60 seconds, not one by one.
2. (c6) Counts are also sent as soon as 500 checks have piled up.
3. (c6) Closing the SDK waits at most one second and then drops what is unsent.
4. (c6) No user attributes are ever included in what is sent.
A. (c4, replaced) On shutdown the SDK waits until the last counts are sent.

pennant/c6b: telling other systems that a flag has changed
1. (c6) A webhook carries the flag name and environment, never the definition.
2. (c6) It carries a revision number so a late delivery can be ignored.
3. (c6) Failed deliveries are retried with growing gaps over an hour.
4. (c6) After 20 failures in a row the hook is paused and its creator mailed.

Notes from c1:
#79 Percentage rollouts bucket users by account id, never by user id, so everyone in one account gets the same answer, because colleagues in the same office must all see or all miss a new feature.
#80 A request without a logged-in account always evaluates a feature flag as off, whatever its rollout percentage.
#81 Each feature flag has its own fixed seed, so changing its percentage keeps the same accounts in, and a flag reuses another flag's seed only through an explicit link field, so the same accounts are not test subjects for every flag.
#82 The docker compose Postgres container is mapped to host port 5433 because a local Postgres on this machine holds port 5432.
#83 Feature flag names take the form team.thing in lowercase with a dot between, and the team prefix must be an existing team.
#84 A feature flag name is never reused, even after the flag is deleted, because old binaries still ask for it by name.
#85 The makefile calls plain python3 instead of python3.9, because the Python version is pinned in the project file.

Notes from c2:
#106 A kill switch on a feature flag serves off to every account except the staff account, which stays on so the problem can be reproduced; it applies at once, needs no approval, and locks the flag against edits while killed, because someone may be fixing it mid-incident.
#107 Turning a killed flag back on requires a second user to confirm it and enter a reason, because turning a killed flag on should not be easy.
#108 The audit log stores the whole flag definition before and after each change as JSON, because diffs mislead when the schema changes, and entries are kept for 400 days because auditors ask about the previous year.
#109 Audit log entries for changes made with an API token show the token and the person who created that token.
#110 CI's Go version is 1.23 to match go.mod, which asks for 1.23.
#111 CI's protoc version is pinned to the version in tools.go, because CI installing the newest protoc caused version mismatches.
#113 Deleting a feature flag archives it, and SDKs asking for an archived flag keep getting its last served value, not the code default.

Notes from c3:
#128 The EU region lost API access for 2 days because of a certificate problem, and after 24 hours services fell back to code defaults and billing export turned OFF.
#129 The SDK never expires its cached flag values and serves whatever it last had for as long as the API is unreachable. Until 2026-08-24: the SDK ignored a disk cache older than 24 hours and used the code default.
#130 A flag that has ever had its kill switch used is served off when the SDK cache is more than one hour old, while other flags keep their last cached values.
#131 The SDK logs the 'using stale cache' warning at most once per hour per process.
#132 The Python SDK no longer supports Python 3.8, which was removed from the CI matrix because it is past end of life, and the minimum version is raised in the package metadata.
#133 The call formerly named FetchAll is now named Snapshot in both SDKs and the server handler.
#134 A flag at 100% with no edits for 45 days is reported by a weekly Monday mail to its owner, and from the fourth mail a copy goes to the owner's whole team.
#135 A flag tagged permanent is kept off the stale-flag list while its owner is still there, and is listed anyway once the owner has left.
#136 make dev starts only the Postgres container defined in the compose file, since the Makefile no longer starts its own.
#137 The mailer tests use an in-memory sender in place of a fake SMTP server.
#139 The promote handler is promoteFlag in api/env.go, and the copy of the flag definition happens in mergeDefinition.

Notes from c4:
#150 A feature flag cannot be deleted if it was evaluated in production in the last 35 days, because a finance monthly job broke after its flag, unused for three weeks, was deleted. Until 2026-08-27: cannot be deleted if evaluated in any environment in the last 7 days.
#151 Evaluations in staging do not count toward the deletion window of a feature flag, because a nightly staging cron evaluates every flag.
#152 The run-at time of a scheduled feature flag change is Dublin time, and the form takes Dublin time whatever the browser says, because people in the other offices never converted the time right.
#153 A scheduled change to a feature flag is cancelled and its creator notified if anyone edits the flag after it was scheduled, because the schedule otherwise reapplied an old definition over a manual change.
#154 Scheduled feature flag changes due from Friday 15:00 Dublin time are held until Monday.
#155 CI has a step that fails when the OpenAPI spec no longer matches the handlers, because the spec kept going out of date.
#157 The Python SDK sends its evaluation counts at exit through an atexit handler as well as through close().

Notes from c5:
#178 The deploy script runs the database migrations itself before the server binary is swapped, and it stops the deploy if a migration fails.
#179 The production segment used by the ui.newnav flag holds the real beta customers.
#180 Promoting a flag never copies segments: the target environment's own segment with the same name is used, and the promote is refused if that segment does not exist. Until 2026-09-08: segments the flag uses are copied along with it.
#181 The Go server binary is about 24 MB, or about 17 MB with debug symbols stripped, and the release build strips those symbols.
#182 CI runs the Go tests with the race detector (go test -race), which adds about a minute to the run.
#183 When several conditions on one flag match, a matching condition that serves off makes the flag off wherever it sits in the list.
#184 A flag that refers to an empty segment serves off to everyone, because an empty segment means the CRM sync has broken.
#185 The project's ESLint is v9 and uses the flat config format.
#186 Email domain conditions compare the whole domain for exact equality with no subdomain matching, so corp.io does not match evilcorp.io.

Notes from c6:
#303 Lambda functions showed zero evaluations in the dashboard because they are frozen or killed before the 60-second timer fires.
#304 The SDKs send evaluation counts once 500 checks have piled up, as well as every 60 seconds, whichever comes first.
#305 The SDK close call gives up after one second and drops any counts not yet sent, because a deploy hung waiting on it. Until 2026-11-15: shutdown waited until the last batch of counts was sent.
#306 The lambda example's package.json uses the workspace package rather than a local path, because the old local path no longer exists.
#307 The evaluation counts payload must hold only flag, value and count, never user or context attributes, because nothing about the user may go into it.
#308 The test folder is excluded from the TypeScript build config, because a merge had pulled it in and slowed tsc.
#309 Evaluate takes about 2 microseconds locally according to the benchmark, and there is no production metric for it.
#310 Flag change webhooks send only the flag name, the environment and an increasing revision number, not the definition, because the definition contains customer ids and the revision lets receivers ignore a late arrival.
#311 The TypeScript SDK exports a WebhookEvent type describing the flag change webhook payload.
#312 Failed webhook deliveries are retried with back-off spread over an hour, because the team's webhook receiver was down all afternoon and was hammered by immediate retries.
#313 After 20 consecutive webhook delivery failures the hook is paused and an email is sent to whoever set it up.

# picot

picot/c1a: taking on work on clothing that the customer already owns
1. (c1) A customer's own item is accepted only with a spare one or a signed note that spoiled items are not replaced.
2. (c1) Waterproofs with a membrane are taken only for a design on the sleeve, never on the body.
3. (c1) The customer initials the care label of each item at the counter.

picot/c1b: ownership, fees and keeping of a customer's digitised logo
1. (c1) The customer gets the stitch file only by paying a separate release fee.
2. (c1) The digitising fee comes back as credit once 100 pieces with that logo have been ordered.
3. (c1) Resizing a design by more than 15 percent counts as a new digitising job.
4. (c1) Five years after the last order the customer is asked before the file is deleted.

picot/c2a: what happens when a piece is damaged on a machine
1. (c2) The replacement garment is ordered the same day, before the customer is rung.
2. (c2) The rest of the order is sent, and the workshop drives the late piece round to the customer.
3. (c2) Damage is logged by machine and head, never by operator.
4. (c2) A head with three spoils in a week is taken out of the queue until serviced.

picot/c2b: where a design goes on a garment and at what size
1. (c2) Left chest is lined up with the second button down and in from the placket, never from the collar.
2. (c2) For children under nine the design is shrunk to 80 percent.
3. (c2) Caps with a seam down the front take no lettering under 8 mm high.

picot/c3a: taking in lists of personal names to be stitched
1. (c1) Names are stitched exactly as typed, odd capitals included, with no auto-correction.
2. (c3) A name longer than 14 characters goes back to the customer to shorten and is not shrunk.
3. (c3) Repeated names in a list are not removed; the customer is asked about them once before work starts.

picot/c3b: how waiting jobs are arranged on the embroidery machines
1. (c3) Jobs are grouped by the backing they need, not by thread colour.
2. (c3) White garments run first thing in the day, before any dark thread.
3. (c3) Jobs under six pieces go on the single head, not the six head.

picot/c4a: how the price on a quote is worked out and how long it lasts
1. (c2) The price per piece goes by stitch count in steps of 5000.
2. (c4) The quantity discount starts at 12 pieces of one design, counted across garments and colours.
3. (c4) Names are charged one by one and never count towards the discount.
4. (c4) A quote is good for 45 days, except that school quotes from before August hold until October.
A. (c2, replaced) The quantity discount starts at 25 pieces.

picot/c4b: orders that somebody wants sooner than usual
1. (c4) Only Sal can accept a rush; the counter may note the request but not promise a date.
2. (c4) A rush costs a flat 20 pounds per order.
3. (c4) A new design cannot be rushed unless it is lettering only.
4. (c4) No rush orders are taken in the last two weeks of August.

picot/c5a: what is done when a colour of thread has run out
1. (c3) A substitute shade must come from the same maker.
2. (c5) Club and school crests never get a substitute, and no part of the job, names included, is stitched until the cone is in.
3. (c5) On other work the customer is texted a photo of the two cones side by side and must say yes.
4. (c5) An agreed substitute is saved on the customer's design and used again on reorders.
A. (c3, replaced) The operator may pick the closest shade himself and carry on.

picot/c5b: how finished pieces are bagged and labelled for collection
1. (c5) Orders with more than ten names are bagged per person; ten or fewer go in one bag in list order.
2. (c5) Children's bag labels carry only the line number from the customer's list, no name.
3. (c5) A box with pieces still to come gets orange tape, and the collection text says how many will follow.

picot/c6a: getting the customer's agreement to a design before stitching it
1. (c4) A new design is approved from a photo of a sew-out on the same fabric, not from a screen render.
2. (c6) Silence is never approval; after five days the job leaves the queue and somebody phones.
3. (c6) An unchanged reorder needs no new approval unless more than 18 months have passed.
A. (c4, replaced) With no reply after three days the job goes ahead.

picot/c6b: checks on artwork that belongs to somebody other than the buyer
1. (c6) A club or school crest needs written permission on file, even for one shirt for a parent.
2. (c6) A permission lapses after two years and is asked for again.
3. (c6) Band and film artwork is refused outright, with no permission upload offered.

Notes from c1:
#1 Brought-in customer items are accepted only if the customer also brings a spare item or signs a note saying spoiled items are not replaced, and the counter screen will not save the order without one of these.
#2 Waterproof garments with a membrane may only be decorated on a sleeve, never on the body, because the body lets rain in.
#3 Customers initial the care label at the counter so there is no dispute over which garment was theirs, and the order cannot be saved until the label is ticked as initialled.
#4 The project was upgraded to Elixir 1.17, and its one deprecated mailer config line was changed.
#5 Customers never receive a logo's stitch file as part of an order; they can buy it for a separate release fee.
#6 The digitising fee is returned to the customer as account credit once their logo has had 100 pieces ordered, with a running count kept per logo.
#7 Resizing a logo by more than 15 percent either way needs a new digitising job, while resizing within 15 percent reuses the existing file.
#8 Customer files are kept for five years from the last order, and the customer is asked before a file is deleted, checked by a yearly run that lists files untouched for five years.
#9 Customer names are stored exactly as typed, with their capitals left alone and no auto-correction, because title-casing breaks names like McKenna, Mc and van; only stray spaces at the ends are stripped.

Notes from c2:
#187 When a piece is spoiled, its replacement is ordered the same day, before the customer is rung.
#188 When a piece is spoiled, the rest of the order is sent without waiting, and the replacement piece is driven round to the customer by the team rather than collected.
#189 Spoiled-piece records show the machine and head number but no operator, because the team does not want Jamie to feel blamed.
#190 A machine head with three spoiled pieces within seven days is taken out of the queue until a service is recorded.
#191 Left chest logos are placed from the second button down and in from the placket, never from the collar, because collars differ in shape and Jamie and Nan once placed logos differently and a customer noticed.
#192 Designs for children under nine are printed at 80 percent of their size.
#193 Caps with a seam down the front must not carry lettering under 8 mm high, because smaller lettering falls into the seam.
#194 Old orders can be exported to a spreadsheet for the accountant from the orders page, which has a date range.
#195 The logo upload size limit is 20 MB, raised from 2 MB because bigger logo files failed to upload.
#196 Job numbers are shown larger and in bold on the order and queue pages, because Nan could not read them at the old size.
#197 The job sheet is meant to fit on one page.
#198 Quote prices per piece are planned to go up in bands by stitch count, one price up to 5000 stitches, the next up to 10000, and so on, read from the digitised file, because Nan and Mum were giving different prices.

Notes from c3:
#280 A test that builds a date from the local clock fails on a laptop in a different timezone, so it is pinned to UTC.
#281 Customer names of more than 14 characters must not be shrunk to fit, because shrunk lettering comes out tiny and unreadable, and such names go back to the customer to shorten.
#282 Names over fourteen characters are flagged and the customer is emailed asking for a shorter version.
#283 Repeated names on an import are not removed as duplicates, because two customers with the same name really do occur.
#284 The customer's name list is held until the customer confirms any repeated names, and the customer is asked this a single time.
#285 A single test is run with mix test followed by the file path and a line number.
#286 The python bridge's waiting message is normal: it waits for the machine to finish the current frame before sending the next file and retries every few seconds.
#287 Jamie spends about half of each day rethreading the machines.
#288 The production queue groups jobs by the backing they need rather than by thread colour, because swapping backing is what eats the time.
#289 White garment jobs go first thing each day, before any work with dark thread, because black fluff from dark thread gets onto white garments.
#290 Jobs under six pieces go on the single head and not the six head, because putting two polos on the six head wastes setup.
#291 The royal blue 1843 thread ran out halfway through Friday 2026-11-13.
#293 Planned: thread stock is to be tracked per colour, with an alert when a colour is down to two cones, because the system does not currently track cones.

Notes from c4:
#314 The quantity discount applies from 12 pieces, counted by design across garments and colours. Until 2026-11-15: discount applies from 25 pieces.
#315 Names on garments are charged per name and never count towards the quantity discount.
#316 Quotes are good for 45 days, except school quotes ordered before August, which hold until October.
#317 The counter can record a rush request but cannot promise a date; only Sal can confirm a rush.
#318 A confirmed rush adds a flat 20 quid per order, not a percentage.
#319 Rush is offered only on designs already on file or on lettering-only designs.
#320 No rush jobs are taken in the last two weeks of August, the school uniform rush.
#321 The shop PC writes its logs to the log folder next to the app, one file per day.
#322 New designs are sewn out on a scrap of the same fabric, and customers approve a photo of that sew-out rather than the screen render.

Notes from c5:
#324 A thread colour is never swapped on a club or school crest, because a substituted maroon on a cricket club crest upset the club's chairman.
#325 When a thread colour is short, no part of the job is done early, not even the names, and the whole job waits until the colour arrives.
#326 A substitute thread colour is held until a photo of the two cones side by side has been texted to the customer and the customer has said yes. Until 2026-11-29: the job sheet let the operator pick the nearest maker shade and carry on without asking the customer.
#327 An accepted substitute shade is saved to that customer's design and used on their reorders, so the next order matches the last.
#328 A small colour swatch, using the maker's colour values, sits beside each thread colour number on the job sheet and the queue page.
#329 Thread colour swatches are set to print, because browsers leave out background colour when printing unless told otherwise.
#330 The queue page was slow because each swatch looked up its colour separately, and loading all the colours once fixed it.
#331 Kit orders with over ten names are packed one bag per wearer, and ten or fewer names all go in one bag in list order, because a mum once took home the wrong kids hoodie.
#332 Child order labels carry only the line number from the order list, with no names on the outside.
#333 When part of an order is still to come, the box is taped with orange tape and the collection text states how many items are still to follow.

Notes from c6:
#355 A proof that the customer never answers is never treated as approval; after five days it leaves the queue and a person phones the customer, and nothing is stitched without a real approval. Until 2026-12-06: proof auto-released to the queue after three days without a customer reply.
#356 A reorder with an unchanged design skips the proof unless more than 18 months have passed since the last proof for it.
#357 Project emails were landing in spam because the sending domain was missing a record that mail providers look for, and adding that record at the domain host fixed delivery.
#358 Most of the uploaded storage was sew-out photos kept at full phone size.
#359 The machine 2 PC clock ran an hour out because it was not syncing its time automatically, and turning on automatic time sync in its system settings fixes this.
#360 Crest orders are blocked until a written permission from the club or school is on file, whoever is ordering, even for a single shirt for a parent.
#361 A written crest permission expires after two years, and the next order for that club or school asks for a new one.
#362 Band and film artwork is always refused at the counter, and no permission upload is offered for it.
#363 The counter's refusal message for band or film artwork reads: "Sorry, we can't stitch band or film artwork, but we'd love to help with a design of your own."

# putlog

putlog/c1a: what somebody sees and gets from the codes fixed to scaffolds
1. (c1) Someone who is not the firm's staff and scans a tag sees only the status word, the load class and the office phone number, never the client's name.
2. (c1) When a scaffold is red, the view for outsiders leaves the load class out altogether.
3. (c1) A replaced tag's old code is dead, and scanning it only says to ring the office.

putlog/c1b: how gear coming back to the yard is recorded and charged
1. (c1) Tubes are recorded by weighing the stillage, while boards are counted by length.
2. (c1) The driver's and the yardman's figures are both kept side by side, and the bill follows the yardman's.
3. (c1) A shortage is not billed to the client until fourteen days after the strike.
4. (c1) A bent tube is charged to the client as scrap only if there is a photo of it, otherwise the firm bears it.

putlog/c2a: the certificate and signing when a finished scaffold is passed to the client
1. (c2) With nobody from the client on site the gang leader may hand over unsigned, but must attach a photo of the ladder locked off.
2. (c2) A part handover names on the certificate the elevations that may be used.
3. (c2) Before the client signs, the load class is shown large on a screen of its own.
4. (c2) On domestic jobs the certificate goes to the builder who ordered the scaffold, not to the householder.

putlog/c3a: when the next routine inspection of a standing scaffold falls due
1. (c3) Each site has a fixed inspection weekday, and a visit up to two days early does not move it.
2. (c3) When the inspection day is a bank holiday the visit moves to the working day before, never after.
3. (c1) Sites with the client's own competent inspector are listed greyed out and are never chased.
A. (c1, replaced) The next inspection is due seven days after the previous one was signed.

putlog/c3b: reports that another trade has interfered with a standing scaffold
1. (c3) Any gang member can turn a tag red, but it goes green again only when a supervisor scans it at the scaffold.
2. (c3) A missing tie is always red, while a missing toe board is amber unless that side is over a public pavement, when it is red.
3. (c3) The report records only which trade did it, never a person's name.
4. (c3) The first alteration on a site is put right free, and each later one is billed as a call-out at the same price.

putlog/c4a: records made and sent from phones on sites with poor signal
1. (c2) A record signed without signal keeps the time it was signed on the phone.
2. (c4) If two phones hold an inspection of the same scaffold, both are kept and the tag shows amber until a supervisor picks one.
3. (c4) Records from a phone whose clock is more than ten minutes out are flagged for the office.
4. (c4) Anything signed that has not reached the server by six in the evening is listed for the office with the signer's name.

putlog/c4b: testing the fixings that tie a scaffold into the wall
1. (c4) At least four anchors are tested on any job, and one in eight where there are more than forty.
2. (c4) A failed anchor is sprayed orange and left in the wall so the hole is not used again.
3. (c4) The reading is entered by a second man, not the one doing the pull.
4. (c4) The meter's serial number is given as a photo of its sticker and is never typed.

putlog/c5a: when hire is charged on a scaffold and what is taken off
1. (c2) Hire runs from the Monday after the handover is signed.
2. (c5) Hire ends three days after the client asks to come off hire, or on the day the strike starts if that is sooner.
3. (c5) Each day a scaffold is red through the firm's own fault takes two days off the bill.
4. (c5) The first eight weeks are in the erection price, so hire is billed only from week nine.
A. (c2, replaced) Hire stops on the day the client asks for the strike.

putlog/c5b: jobs that need an engineer's design before work on them
1. (c5) A design is needed for anything sheeted at all, or with a loading bay over two lifts.
2. (c5) Such a job can be pencilled into the diary, but no gang can be assigned until the drawing is attached.
3. (c5) After a new revision the gang leader must tap to confirm he has seen it before the day's job opens.
4. (c5) Drawings are filed under the site address, not the client, so a later job there brings them up.

putlog/c5c: pictures taken of the work and who gets to see them
1. (c5) A handover needs a photo of each elevation from across the road and one of the base at its worst corner.
2. (c5) The client sees only the handover-day photos; inspection photos stay with the firm.
3. (c5) Photos are shrunk to 1600 pixels, but originals are kept for any job that has had a red tag.

putlog/c6a: what happens to standing scaffolds when rough weather is forecast
1. (c6) Netted scaffolds are flagged for an extra inspection from 45 mph gusts and solid sheeted ones from 35, while open ones are left alone.
2. (c3) Whoever did the last routine inspection of a scaffold may not do its storm visit.
3. (c3) Nothing is sent to the client automatically; the office rings them.
4. (c6) The check runs at five in the morning, before anyone leaves the yard.
A. (c3, replaced) Sheeted and netted scaffolds alike are flagged when gusts go over 40 mph.

putlog/c6b: checking qualifications when people are put on a job
1. (c6) An expired card still passes for thirty days if a renewal course date is entered.
2. (c6) Expiry warnings go to the man himself first, and to the office only if there is no course date three weeks later.
3. (c6) Two trainees are never put in the same gang, even with their mentors there.
4. (c6) The driver never counts as one of the gang, whether he holds a card or not.

Notes from c1:
#10 Someone who is not firm staff scanning a scaffold tag sees only the status word, load class and office phone, never the client name, because a rival scaffolder read client names off the fence.
#11 When a scaffold is red, the public view of its tag shows only the status and office number, with no load class, because a bricklayer saw 'general purpose' and loaded it.
#12 A replaced scaffold tag code stays in the table marked dead, is never reissued, and when scanned shows only a 'ring the office' message.
#13 The job record type is named Job rather than HireJob, because jobs are not only hire work.
#14 The database table behind the Job type still has its old name, so the rename needed no migration.
#16 Sites where the client's own competent inspector does the inspections are still listed greyed out on the due list and are never chased.
#17 Tubes are never counted; tube stillages are weighed instead.
#18 Boards are counted by length.
#19 Strike counts from the driver and the yard are both kept, and the invoice is billed from the yard figure with the driver's figure shown beside it.
#20 A shortage stays pending for 14 days from the strike before it goes on the client's bill, because half the time the gear is sat on another lorry, and it can be cleared if the gear turns up.
#21 A client is charged for a bent tube only if there is a photo of it bent; without a photo the loss is written off by the firm.

Notes from c2:
#69 The duplicate key error on handover_pkey happens because the app retries a handover upload when the server reply is slow, and the server then inserts the same handover a second time.
#70 An unsigned handover is allowed only with a photo of the locked-off ladder attached, labelled clearly on the certificate, because the site is often empty at 4pm.
#71 A part handover has no free text note; the gang leader ticks which elevations can be used and they are named on the certificate.
#72 The certificate PDF's built-in Helvetica had the wrong encoding, so the pound sign showed as a box, and embedding a proper font fixed it.
#73 The logo at the top of the certificate is a small PNG scaled up, which makes it look fuzzy; a vector logo file placed in assets would replace it.
#74 The team wants the load class shown alone on a full screen in large type before the signature pad, because clients keep saying nobody told them it was light duty.
#75 On domestic jobs the certificate is addressed only to the builder who ordered the work, not to the householder.
#77 The project has no Makefile because its scripts were moved into package.json.
#78 The handover signing time stored and shown must be the time the client signed on the phone, not the time the upload reaches the server, because estate jobs have poor signal and uploads can arrive hours later.

Notes from c3:
#166 Each site wants its inspection on a fixed weekday, and an inspector may do the visit up to two days early without moving that weekday. Until 2026-09-02: due seven days after the last signed inspection.
#167 When a bank holiday falls on a site's inspection day, that week's visit moves to the working day before and never to the working day after.
#168 The planned alteration report is to let any gang member turn a scaffold tag red, while only a supervisor scanning the tag on site can turn it green again.
#169 The planned alteration report is to mark a missing tie always red, and a missing toe board amber, or red when that side is over a public pavement.
#170 The alteration report records only the trade of the person who made the change, such as electrician or roofer, and never a person's name, because a named worker got the firm into a row last year.
#171 The first alteration on each site is put right free for the client, and each later alteration adds a fixed call-out charge to the bill at the same price.
#172 The planned alteration icons are to show amber as a triangle and red as a cross, so shape tells the two apart as well as colour.
#174 About one in eight old jobs has a blank postcode field.
#175 The storm visit for a flagged job must not be done by whoever did that job's last weekly inspection, so that a fresh inspector does it.
#176 Nothing is sent automatically to the client after a storm flag, and the office rings the client instead.
#177 The Go tests have no make target; they are run with go test ./... from the server folder.

Notes from c4:
#200 When two phones record the same scaffold inspection offline, both records are kept and the tag shows amber until a supervisor chooses which record is right.
#201 Dave's phone often reports its clock as 2019, about half the time.
#202 Offline records from a phone whose clock is more than 10 minutes off the server clock are flagged in the office queue, with both times shown.
#203 Anything signed on site that has not reached the server by 6pm goes on a list for the office with the name of the man who signed it.
#204 A list screen that does not refresh needs useFocusEffect rather than useEffect, because useEffect runs only when the screen mounts and useFocusEffect runs each time the screen is returned to.
#205 The splash screen image is set to contain with a matching background colour, because cover stretched it on the tablet.
#206 The Xcode signing certificate expired, and automatic signing in the project settings creates a fresh one.
#207 Anchor pull-test results were recorded on paper, which got lost, which is why a digital test sheet is planned for each job.
#208 The planned anchor test sheet requires at least four anchors tested on any job, rising to one in eight anchors once a job has more than forty.
#209 A failed anchor is sprayed orange and left in the wall so that nobody uses that hole again.
#210 The planned anchor test sheet requires the reading to be entered by a second person, not the one doing the pull, because testers had been rounding readings up.
#211 The planned anchor test sheet takes the meter serial as a photo of its sticker, with no text entry.
#212 The scaffolding inspection app is at version 0.9.0, tagged locally and not yet pushed.

Notes from c5:
#213 Hire ends three days after the client's off-hire request, or on the day the strike starts if that comes first, because stopping hire on the day the client rings loses money while the gear sits on site until it can be collected. Until 2026-09-25: hire ran until the day the client asked for the strike.
#214 Each red day caused by the company's own fault comes off the hire bill twice.
#215 Hire is billed only from week nine, because the first eight weeks are included in the erect price.
#216 Money is stored and added as whole pence, because summing it as floating point gave totals such as 1249.9999999.
#217 A job with any sheeting, or a loading bay over two lifts, needs an engineer's drawing.
#218 The office still books the date in the diary for a job needing a drawing, but no gang is assigned until the drawing is attached.
#219 A gang leader must confirm each new drawing revision before the day's job opens to him.
#220 Drawings are filed under the site address rather than the client, so the next job at that site brings them up.
#221 A handover needs one photo of each elevation taken from across the road and one of the base at its worst corner before it can be submitted.
#222 The client portal shows only the handover-day photos, and inspection photos stay with the company.
#223 Uploaded photos are shrunk to 1600 to cut the storage bill, but full originals are kept for any job that has had a red tag.

Notes from c6:
#334 The storm check flags netted scaffolds when forecast gusts reach 45 mph and fully sheeted scaffolds when they reach 35 mph, because solid sheeting catches far more wind than netting; open scaffolds are left out. Until 2026-12-01: flagged sheeted or netted scaffolds when forecast gusts went over 40 mph.
#335 Server logs are rotated daily and kept for two weeks, because logs that were never rotated filled the server disk.
#336 The health check timeout is five seconds, because the nightly database dump takes longer than one second and the check was paging the developer at night for nothing.
#337 Crew cards are to be stored per person with their expiry dates and checked when a crew member is assigned.
#338 An expired crew card blocks assignment unless a renewal course date is entered, in which case the card passes for up to thirty days past expiry, so that a man is not locked out on the day.
#339 A gang must never have two trainees, even when their mentors are present, and assignment refuses a second trainee on a gang.
#340 A driver listed on a job is never counted as one of the gang, whether carded or not, because drivers are off fetching gear for half the day.

# wellspring

wellspring/c1a: how bags and sample tubes are tied to the donor at the chair
1. (c1) The bag and every sample tube are scanned in the same chair session, and the chair is not freed until the tube count matches.
2. (c1) No barcode number can ever be typed in by hand.
3. (c1) If any label will not scan, the donor's whole label set is voided and a fresh set is printed.
4. (c1) A voided number is never issued again, even if it was never used.

wellspring/c1b: what happens when the finger-prick haemoglobin test reads low
1. (c1) A low reading is repeated once on the other hand before the donor is turned away.
2. (c1) The donor-facing screen shows no number, only 'a little low today', while the nurse sees the figure.
3. (c1) Two visits in a row turned away for low haemoglobin put the donor on the list for a letter from the service's doctor.

wellspring/c2a: handling one person who appears under two donor records
1. (c2) Records are merged only by staff with the donor present and showing ID, never automatically or from the office list.
2. (c2) The merged record keeps the stricter deferral, and the donor does the full first-time interview again at the next visit.
3. (c2) The old donor number keeps working and leads to the surviving record.

wellspring/c2b: working out whether recent travel stops someone from giving blood
1. (c2) An airport transfer counts as a visit only if the donor left the airport overnight.
2. (c2) If the donor cannot say which region they were in, the strictest region of that country applies.
3. (c2) The donor is never shown 'you cannot donate', only the first date on which they can.

wellspring/c3a: how van tablets and the server catch up after working without signal
1. (c3) Questionnaire answers from two tablets are never mixed; the nurse picks one whole set.
2. (c3) Deferrals are uploaded before any other record.
3. (c3) A tablet that has not synced for 24 hours cannot open a new drive.
4. (c3) A tablet keeps a drive's data until the server has listed every donation number back.

wellspring/c3b: what staff do when a donor rings in unwell after giving
1. (c3) Saving such a call, for any donation of the last 14 days, puts every unit from it on hold at once without waiting for a doctor.
2. (c3) A hospital that already has a unit is phoned, not emailed, and the screen stays open until the person spoken to is entered.
3. (c3) The symptoms are written down in the donor's own words, not picked from a list.

wellspring/c4a: the text sent ahead of an appointment and how replies are treated
1. (c4) The reminder goes three days before the appointment.
2. (c1) The reminder never mentions blood group, health or how the last visit went, because phones are shared.
3. (c1) Nothing is sent on a Sunday; what falls on a Sunday goes on Saturday morning.
4. (c4) A reply of no frees the chair at once, and nothing is texted back.
A. (c1, replaced) The reminder goes two days before the appointment.

wellspring/c4b: choosing which units go out to hospitals and what comes back
1. (c4) Oldest units go first, except that newborn exchange orders get only units under 5 days old.
2. (c4) Two O negative units are always held back for the trauma hospital and routine orders cannot take them.
3. (c4) O negative replaces another group only when the blood bank officer clicks to allow it.
4. (c4) A returned unit that was out of the hospital's fridge for more than 30 minutes is discarded.

wellspring/c5a: who can book which places at a mobile drive, and when
1. (c2) First-time donors can book only the two chairs next to the nurse desk.
2. (c2) A donor holds only one future booking, except rare-group donors, who can hold two.
3. (c5) Chairs are kept for walk-ins only from 4pm, and then one chair in three.
4. (c5) No first-time donor is booked in the first half hour of a drive.
A. (c2, replaced) One chair in four is kept for walk-ins all day.

wellspring/c5b: checking the transport boxes when they reach the centre
1. (c1) A box with no logger file is held for 24 hours for the driver to bring the file, and only then treated as too warm.
2. (c1) Only a quality officer can release a quarantined box, never the van nurse.
3. (c5) A box is quarantined when it was over 10 degrees for more than 15 minutes added up over the trip.
4. (c5) Platelet boxes are checked against a range of 20 to 24 degrees.
A. (c1, replaced) Any single reading over 10 degrees quarantines the box.

wellspring/c6a: sending out urgent appeals when stock of a group runs low
1. (c3) Only donors who can actually give by the last offered slot are asked.
2. (c3) Appeals go out 200 at a time, and the next 200 only if slots are still empty after two hours.
3. (c6) A donor gets at most one appeal in twelve weeks, unless they ticked 'call me any time', which removes the limit.
4. (c6) Donors more than 30 km from every drive with a free chair are left out.
A. (c3, replaced) A donor gets at most one appeal in six weeks.

wellspring/c6b: the waiting time before someone may give whole blood again
1. (c6) A donation stopped with less than half a bag still counts as a full one for the wait.
2. (c6) Only the medical officer can shorten the wait, by at most two weeks, for one visit, with her name recorded.
3. (c6) After a platelet donation the wait for whole blood is only four weeks.

Notes from c1:
#22 On the chair screen, the bag and every sample tube must be scanned in the same chair session, and the chair stays locked until the tube count matches the scans.
#23 On the chair screen, nobody ever types a number; every value comes from a scan.
#24 When a label on the chair screen will not read, the whole set for that donor is voided and a fresh set is printed.
#25 A voided label number is never used again, even if it was never stuck on anything.
#27 Reminder texts contain only the appointment time, venue and how to cancel, never blood group, health or how the last visit went, because people share phones and the text pops up on lock screens.
#28 Reminder texts are never sent on a Sunday.
#29 A reminder that would fall due on a Sunday is sent on the Saturday morning before instead.
#30 TextSender, formerly SmsGateway, is the one sender used for texts and for the voice fallback, because the old name was misleading.
#31 compose.yml runs the server together with Postgres.
#32 compose.dev.yml adds hot reload and a fake SMS sender on top of compose.yml.
#33 A low finger-prick reading is repeated once from the other hand before a donor is turned away, and the donor is deferred only if that second reading is low too.
#34 The donor side of the tablet must never show the finger-prick number; it shows only the phrase 'a little low today', while the nurse sees the figure.
#35 A donor turned away for low finger-prick readings on two visits in a row is put on a list so the doctor writes to them.
#36 The team wants each cool box's logger file checked when the box arrives.
#38 A cool box with no logger file is held for 24 hours for the driver to bring the file in, and after that it counts as too warm.
#39 Only a quality officer can release a quarantined cool box, not the van nurse however sure they are.

Notes from c2:
#40 Donor records are never merged automatically, because twins, fathers and sons can share the same name and date of birth.
#41 Staff merge two donor records only with the donor present and showing ID, never from the office list.
#42 When two donor records are merged, the surviving record keeps whichever deferral is stricter.
#43 A donor whose two records are merged does the full first-time interview at her next visit.
#44 After two donor records are merged, the old donor number stays valid as an alias that resolves to the surviving record, because it is printed on the donor's card.
#45 The bundled Flyway version predates Postgres 17 support, and a minor version bump silences its warning while the migrations run unchanged.
#46 The travel questionnaire should have the donor pick countries and dates so the system works out the next eligible date, instead of the nurse doing it from a paper list.
#47 An airport transfer counts as a visit for travel deferral only if the donor left the airport overnight.
#48 When a donor cannot say which part of the country they were in, the strictest region's deferral applies.
#49 The travel deferral result never says the donor cannot donate; it shows only the first date they can donate.
#50 The date picker must use day-month-year order, not American month-day-year order.
#51 The admin list CSV export starts with a byte order mark so that Excel opens accented names correctly.
#53 First-time donors can only book the two chairs next to the nurse desk, because they need watching.
#54 A donor may hold only one future booking, and donors in rare blood groups may hold two.

Notes from c3:
#87 Conflicting offline questionnaire sets are never mixed; the nurse sees both complete sets and picks one of them entire.
#88 When signal comes back, the sync queue sends deferrals before any other record, ahead of photos.
#89 Consent form photos are scaled to 1600 px wide at capture, which cuts each from about 3 MB to about 300 kB and keeps them readable.
#90 A drive cannot be opened on a tablet whose last full sync is older than 24 hours.
#91 A tablet must not delete a drive until the server has listed back every donation number.
#92 The dev server reads the PORT environment variable and falls back to port 8080.
#93 When a donor-called-back action is saved, every unit from that donation goes on hold at once, without waiting for a doctor.
#94 If a hospital has already received units from that donation, someone phones the hospital, and no email is sent.
#95 The donor-called-back screen stays open until the staff member types who they spoke to at the hospital.
#96 Symptoms reported in a donor-called-back call are written down as free text, exactly as the caller said them, not picked from a list.
#97 The donor-called-back action applies to any call made up to 14 days after donating.
#98 The fridge list was slow because it loaded every unit ever stored, and it was changed to load only units still in stock.
#99 The fridge list unit column sorts numerically, because sorting it as text put 10 before 9.
#100 Gradle tests are skipped on the command line with -x test.
#101 The team runs out of O neg every other week.
#102 Planned, not yet built: an urgent appeal text to O negative donors, sent when O negative stock falls below a level the developer has yet to set.
#103 Urgent appeals go only to donors who can give by the last slot offered, because donors deferred past that slot were sent one last time and were cross.
#104 A donor receives at most one urgent appeal in six weeks.
#105 Urgent appeals are sent in batches of 200, and the next batch goes out two hours later only if slots are still empty.

Notes from c4:
#140 The nightly backup keeps 30 days of archives, and older archives are deleted only after they are confirmed on the second disk with matching checksums, because the dump failed for lack of space when old archives were never pruned.
#141 Appointment reminder texts are sent three days before the appointment, at 5pm, because people cancelled after the reminder and there was no time to fill the chair. Until 2026-08-25: sent two days before the appointment, at 5pm.
#142 When a patient replies NO to a reminder, the slot is released immediately and no text is sent back, because the team pays per message.
#143 Hospital orders are filled with the units that expire soonest first.
#144 Newborn exchange orders only receive units less than 5 days from collection.
#145 Two O negative units are always reserved for the trauma hospital and are invisible to routine orders.
#146 O negative units go out in place of another blood group only when the blood bank officer clicks a button, and the order otherwise stays short, because the picker must not substitute O negative silently (from OrderPicker.fill)
#147 Returned units that were out of the fridge for more than 30 minutes are discarded and not restocked, and the return form asks for minutes out of the fridge.
#148 The bench label printer prints 3mm to the left, so its per-printer left offset is set to 24 dots.
#149 The project is at version 2.8.0, with a changelog line for reminders and order picking.

Notes from c5:
#264 The end time of a venue is required in the database, because a drive without one made the booking slot generator fail with a 500 on the church hall drive.
#265 On each mobile drive, every chair is bookable online before 16:00, and from 16:00 one in three chairs is kept for walk-in donors, because walk-ins arrive after work and holding chairs back all day left chairs empty at the school drive. Until 2026-10-26: one chair in four stays off the online booking page all day.
#266 The team wants no first-time donor slots in the first 30 minutes after opening, because the team is still setting up and a long first-time interview backs everything up.
#267 Short spikes to 11 or 12 °C in cool box logs come from the lid being opened to drop bags in, so they do not show a real warm-up.
#268 A cool box is quarantined only when the minutes above 10 °C added up over the trip exceed 15, because short lid-opening spikes were quarantining boxes that quality found fine. Until 2026-10-26: A cool box with any logger reading over 10 degrees is quarantined.
#269 Platelet boxes are checked against a 20 to 24 °C range instead of the red cell limit, because platelets are normally kept warm.

Notes from c6:
#364 The order picker tests started a fresh Postgres container for each test class, which made the test run take about 9 minutes; sharing one container brought it to about 3 minutes.
#365 OrderPickerTest was flaky because the order picker built expiry dates from the current time and failed just before midnight, so the tests now give the picker a fixed clock.
#366 Donors are asked in appeals no more often than every twelve weeks, except donors who tick "call me any time", who have no limit, because regulars were being asked every time there was a shortage.
#367 Donors more than 30 km from every drive with open chairs are left out of appeals.
#368 The server writes its log files in UTC, while the admin screens convert times to local time.
#369 Any donation that was started starts the full waiting period, however little was collected, because a donor whose bag was stopped at 150 ml and who felt faint was allowed to book again.
#370 Only the medical officer may shorten the donation wait for some rare blood group donors when the team is desperate, by at most two weeks, for one visit at a time, with her name kept on the record.
#371 After a platelet donation, a donor must wait only four weeks before a whole blood donation.
