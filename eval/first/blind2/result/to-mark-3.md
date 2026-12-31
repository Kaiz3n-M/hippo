
# backdrop

backdrop/c1a: safeguards while pictures are copied off the camera memory card
1. (c1) Every import writes two copies, one to the laptop and one to an external drive.
2. (c1) Without the external drive plugged in no import starts.
3. (c1) The app never deletes or formats anything on the card.

backdrop/c1b: reading the pupil lists that a school sends in
1. (c1) A pupil without a school number gets one of the tool's own.
2. (c1) Rows with similar names are never merged, but shown so the teacher can be asked.
3. (c1) Birth date and address columns are thrown away on import.

backdrop/c2a: treatment of children whose families have not allowed pictures
1. (c2) A pupil without permission is left off class sheets and group exports with no placeholder.
2. (c2) Permission counts only once the signed form is scanned in; a yes by phone is still a no.
3. (c2) The pupil's QR card is printed with a red bar.

backdrop/c2b: how single portraits are automatically trimmed and aligned
1. (c2) There is 8 percent of free space above the highest point of hair or headwear.
2. (c2) Eyes sit at the same height on every portrait in a class.
3. (c2) Pictures are levelled by the backdrop seam only, never by the tilt of the head.

backdrop/c3a: linking each shot to the right child in the class
1. (c1) A shot of the pupil's QR card names the frames that follow it.
2. (c1) When a code cannot be read the frames go to an unassigned pile and are never guessed.
3. (c3) Each card carries a six digit number that can be typed in instead.
4. (c3) An assignment made by hand is not exported until a second person confirms it.

backdrop/c3b: how the picture files are named
1. (c3) A file name is made of school code, school year, class and the tool's pupil id.
2. (c3) Pupils' names never appear in file names.
3. (c3) In file names an umlaut becomes the bare letter, such as a for ä and not ae.

backdrop/c4a: which pupils are photographed again and what happens to the pictures
1. (c2) Absent pupils and pictures with a technical fault go on the retake list.
2. (c4) A parent's wish goes on the list, marked as a wish, if made within 10 days of the proofs.
3. (c4) Both pictures are kept, and the first stays selected unless the parent picks the new one.
A. (c2, replaced) A parent not liking the picture is no reason for a retake.

backdrop/c4b: photographing the teachers and other school staff
1. (c4) Staff get no QR cards; the photographer picks their name from a list on screen.
2. (c4) Staff are captioned with title and surname.
3. (c4) A staff portrait goes to the school's board file only after that person has approved it.

backdrop/c5a: layout of the page showing a whole class in small portraits
1. (c5) Pupils are ordered by surname.
2. (c1) Only first names are printed under the pupils.
3. (c1) The teacher is in the centre of the bottom row.
4. (c5) No row has fewer than four portraits and the sheet never runs to a second page.
A. (c1, replaced) Pupils are ordered by first name.

backdrop/c5b: pictures of brothers and sisters together
1. (c5) Sibling pictures are made only on a parent's sign-up, never guessed from surnames.
2. (c5) They are taken in the first break, before the classes.
3. (c5) If one child lacks permission there is no sibling picture, not even a cropped one.

backdrop/c6a: preparing the delivery that goes to the printing lab
1. (c3) No sharpening is applied, since the lab's machine does its own.
2. (c6) Class sheets are sent as TIFF and single portraits as JPEG.
3. (c6) A class whose file count does not match the list is not exported and the missing pupils are named.

backdrop/c6b: clearing out old jobs after the season
1. (c6) Jobs become due 90 days after delivery to the school.
2. (c6) Nothing is deleted until the user confirms it school by school.
3. (c6) Raws and portraits are deleted but finished class sheets are kept.
4. (c6) Without the external drive connected nothing is deleted on either side.

Notes from c1:
#35 The card import writes every imported file to two copies, one on the laptop and one on the external drive, and each copy is verified by checksum.
#36 The card import does not start unless the external drive is plugged in.
#37 The card import app must never delete or format anything on a memory card, because a card was once formatted before two files had been copied.
#38 Memory cards are kept untouched until the school job is delivered.
#39 The thumbnails folder caches previews for the viewer, is safe to delete, and is rebuilt automatically.
#40 Class list rows are never merged on import, and when a pupil has no school number the importer generates an ID instead.
#41 Look-alike pupil names in class lists are shown as pairs so the teacher can be asked to check them.
#42 The class list importer drops the birth date and address columns before anything is saved, because the developer does not want them on the laptop.
#43 A third-party package reads the class list xlsx file, and the project's own code only maps its columns.
#44 Each pupil is given a card with a QR code, which is photographed before that pupil's portraits.
#45 When a QR code cannot be read, the frames that follow it go to an unassigned pile until the next readable code, and the names are never guessed because a wrong name on a face is the worst outcome.
#46 QR code frames must never end up in any exported output handed to customers.
#48 On the class sheet the teacher is placed in the centre of the bottom row.

Notes from c2:
#156 Pupils whose parents refused photos may still be photographed for the school's own file, but must never appear on the class sheet or in group exports, not even as a blank box with a name.
#157 A parent's yes given on the phone does not count; a pupil's photo permission stays no until a scan of the signed form is attached.
#158 QR cards for pupils without photo permission are printed red with a big bar across so the photographer sees them.
#159 The card template is in its own file, card_template.py, split out of scripts/cards.py.
#160 Auto crop leaves 8% of frame height above the highest point of hair or headwear rather than cropping from the face box, because the face-box crop cut off big hair and hijabs.
#161 The eye line is kept at the same height on every portrait within a class, scaling each photo to keep the headroom, otherwise the class sheet looks like a staircase.
#162 Portraits are never rotated to straighten a head, because children tilt their heads naturally; levelling is done only to the backdrop seam.
#163 Preview export was slow because it decoded the raw file every time, and it now uses the file's embedded preview instead.
#164 The retake list holds absent pupils and pupils with a technical fault flagged by the developer (eyes shut, blur), never pupils whose parents dislike the picture.

Notes from c3:
#165 Each QR code card carries a six digit number printed under the code, and typing that number assigns the frames after that card, because cards can be bent or unreadable.
#166 Frames assigned by hand must be confirmed by a second person before they can be exported, because the developer once typed a wrong assignment.
#167 Pupil names must never appear in exported file names, because the files get emailed around.
#168 Exported file names are built as school code, year, class, then the pupil's ID, in that order.
#169 The year in exported file names is the four digit school year, such as 2627, not the calendar year.
#170 Umlauts in school codes used in file names become the bare letter (ä becomes a, not ae), because the lab's school codes must keep the same length.
#171 The lab export writes one folder per class, with the crops and the sheet inside each folder.
#172 Lab export images are converted to sRGB, because the lab prints everything wrongly when given Adobe RGB.
#173 The lab export applies no output sharpening, because the lab's machine sharpens on its own and the result gets crunchy when sharpened twice.

Notes from c4:
#208 The school requires that retakes are taken.
#209 A parent's request for a retake that arrives within 10 days of the proofs going out is added to the retake list with a 'wish' mark, so the team can tell it was not their fault.
#210 The 10-day window for parent retake requests after the proofs go out includes the tenth day.
#211 A retake never replaces the first picture: both shoots are kept, the parent picks which one is used, and if the parent picks neither, the original stays.
#212 Staff are photographed without QR cards, because staff dislike the cards, and the photographer picks each staff member's name from a list on the tethered screen.
#213 Staff captions use the title and surname, for example Mrs Weber, and not the first name.
#214 Nothing of a staff member goes to the school board file until that person has ticked ok on the preview, and each staff member must do this individually.

Notes from c5:
#275 No row on the class sheet may have fewer than four pupils.
#276 The class sheet must always fit on one page, shrinking or reflowing its rows rather than spilling onto a second page.
#277 A disposed-bitmap warning on the class sheet was caused by releasing a bitmap before the page finished drawing, and was fixed by releasing it after drawing.
#278 The class sheet orders pupils by surname for all schools, as the teachers' registers do, and prints first names only. Until 2026-11-15: sorted pupils by first name.
#279 Sibling shots are created only from sibling sign-ups a parent made on the form, never by guessing from shared surnames, because surnames lie both ways.
#280 Sibling shots take place in the first break, before classes, because otherwise the younger child has already left.
#281 A sibling picture is never made if any child in it lacks photo permission, and no child may be cropped out of it.
#282 The day plan printed in a tiny font because the print view was scaled to fit a hidden column.

Notes from c6:
#283 The lab changed machines and now wants the class sheets as TIFF instead of JPEG.
#284 Single portraits stay JPEG when the lab export runs.
#285 Each class folder in the lab export gets a text file with the file count, because the lab lost 3 files the week before.
#286 A class whose file count does not match the expected pupil list is not exported, and the missing pupils are named.
#287 A school asked for photos from three years ago still on the drives to be removed, and the developer considers keeping them unacceptable.
#288 A job's pictures count for deletion 90 days from delivery to the school.
#289 Pictures are never deleted automatically: the developer reviews the list of eligible jobs and clicks each school to confirm.
#290 Finished class sheets are kept and not deleted, because schools reorder them for reunions; only raws and portraits are deleted.
#291 Deletion of a job's pictures must remove them from both the external drive and the laptop, and must not run at all if the external drive is absent.
#292 The project was tagged v3.0 on 2026-11-25.

# bouquet

bouquet/c1a: whether invited people may bring somebody along with them
1. (c1) A companion can be added only if the invitation allows it.
2. (c1) At most one companion can be added.
3. (c1) The companion must be entered with a name.
4. (c1) Children named on the invitation do not count as the companion.

bouquet/c2a: the sheet about food needs that goes to the caterer
1. (c2) The dietary sheet is grouped by table.
2. (c2) Allergies are kept apart from preferences and stand in bold at the top of each table.
3. (c2) Allergy text is printed exactly as the guest wrote it and never merged or tidied.

bouquet/c2b: reserving a supplier for a date so planners don't collide
1. (c2) A hold expires after five days unless it is confirmed.
2. (c2) Holds cannot be queued behind one another once a supplier is full on a date.
3. (c2) A supplier has a number of crews, one by default, which limits holds and bookings on a date.

bouquet/c3a: how guests get placed at tables automatically
1. (c1) Two people listed as a keep-apart pair are never seated at the same table.
2. (c3) The number of seats comes from each table in the venue's plan.
3. (c3) The top table is never filled automatically.
A. (c1, replaced) A round table takes at most eight people.

bouquet/c3b: what happens to the day's schedule when something runs late
1. (c3) A delay pushes all later entries except those with a fixed time.
2. (c3) An overlap with a fixed entry is flagged red and nothing is shortened.
3. (c3) A supplier is messaged only if their own slot moves by 15 minutes or more.

bouquet/c4a: chasing invited people who have not answered the invitation
1. (c2) Reminders are sent once per household, not per person.
2. (c4) They go out 14 and 7 days before the reply-by date.
3. (c4) The reminder names those in the household who have not yet replied.
4. (c4) Parents of the couple get no reminder, as the planner phones them.
A. (c2, replaced) The first reminder goes out 21 days before the reply-by date.

bouquet/c4b: what the engaged pair can see in their own view
1. (c4) A supplier's phone number is shown only in the last week before the wedding.
2. (c4) Suppliers appear only once they are booked.
3. (c4) Something marked as a surprise is hidden from the other partner, its cost included under 'other'.

bouquet/c4c: putting together the order that goes to the florist
1. (c4) An out-of-season flower raises a warning but is not blocked, and needs a substitute on the line.
2. (c4) Stem counts add 10 percent spare and are rounded up to full bunches.
3. (c4) The order locks three weeks before the wedding, after which only the lead planner can change it.

bouquet/c5a: getting the couple's consent for extra spending
1. (c3) Increases of more than £250 need the couple's approval in their view.
2. (c3) Until approved the amount is shown as pending and left out of the total.
3. (c5) Smaller increases since the last approval are added together toward the limit.
4. (c5) A request unanswered for ten days lapses and does not count as approved.

bouquet/c5b: the fallback for bad weather at an outdoor ceremony
1. (c5) An outdoor ceremony cannot be saved without a named indoor room.
2. (c5) The lead planner makes the call by 8am on the day, and without one it stays outdoors.
3. (c5) Once switched indoors it cannot be switched back.

bouquet/c6a: how long details about invited people are kept
1. (c4) The planner is warned before guest data is deleted.
2. (c6) Guest names and households are deleted 18 months after the wedding.
3. (c6) Allergy and diet notes are deleted 30 days after the wedding.
4. (c6) An earlier deletion the couple ask for waits until their thank-you cards are marked as sent.
A. (c4, replaced) Guest data is deleted six months after the wedding.

bouquet/c6b: the printed name cards that go on the tables
1. (c6) A card shows the title and the name as the guest typed it in the reply.
2. (c6) Long names are printed smaller and never cut or abbreviated.
3. (c6) The meal symbol is printed on the back only.
4. (c6) Cards are printed in order of table and then seat.

Notes from c1:
#1 A guest may bring a companion only if their invitation allows it, at most one, and the companion must be given by name with no 'plus one' rows, because the caterer and place cards need names.
#2 Children named on the invitation do not count toward the companion slot.
#3 Pairs of guests who must be kept apart are always seated at different tables.

Notes from c2:
#116 The vite dev server kept reloading in a loop because it was watching the folder where exported PDFs are written, and that folder was then added to its ignore list.
#117 The Elm Barn caterer serves by table, so the dietary sheet is grouped by table, with allergies in bold at the top of each table and preferences listed separately below them.
#118 The dietary sheet must never merge allergy or preference terms such as 'nut' and 'peanut' and must print exactly what the guest wrote.
#119 Lotte has been writing the RSVP nudges by hand every Friday, which the automatic RSVP reminders are meant to replace.
#121 RSVP reminders to a household stop as soon as anyone in that household replies for all of them.
#122 PDF export used excessive memory because the whole guest list with all its associations was loaded for every page, and loading it once and passing it through cut peak memory to about a fifth of the earlier level.
#123 The string trio was double booked by two planners for the same Saturday, because bookings were not checked across planners.
#124 A supplier hold on a date is visible to everyone in the firm, so that planners can see when a supplier is already held.
#125 A supplier hold lasts 5 days and then drops off by itself unless it is confirmed.
#126 Only one hold per supplier per date is allowed, and no queue of waiting holds is kept.
#127 The marquee supplier has several tents and so can have several crews, which is why a supplier can have a capacity greater than one.
#128 Each supplier has a capacity that defaults to one, and holds and bookings together cannot exceed that capacity on any date.

Notes from c3:
#146 The team wants the word 'supplier' used in place of 'vendor' in the user interface, because they kept saying both.
#147 The manor's round tables seat 10 guests, so the eight-guest limit does not fit there.
#148 Each table's seat count is set per table in the venue's floor plan rather than by one fixed limit. Until 2026-09-11: round tables hold at most eight guests.
#149 The top table is never filled automatically; the couple seat it themselves, because there was an earlier row about it.
#150 When a guest declines, they are removed from their seat.
#151 When a timeline entry is delayed, every later entry without a fixed time moves by the same amount, because a 25-minute late ceremony once forced every later line to be retyped by hand.
#152 Timeline entries with a fixed time, such as sunset photos and the band curfew, do not move when an earlier entry is delayed.
#153 If a moved timeline entry runs into a pinned entry, it is flagged red and not squeezed in, and the developer decides what to do.
#154 Suppliers are texted about their timeline slot only when it has moved 15 minutes or more from what they were last told, not for every small nudge.
#155 A budget change that raises the total by more than £250 needs the couple's approval in their view, and until then it is shown as pending and left out of the total, because a couple once found £900 of lighting added without being asked.

Notes from c4:
#240 RSVP reminders are sent 14 days and 7 days before the reply-by date, because 21 days was too early since people had not yet opened the invite. Until 2026-10-30: RSVP reminders were sent 21 days and 7 days before the reply-by date.
#241 RSVP reminders name the members of the household who have not yet replied.
#242 RSVP reminders are never sent to the couple's parents, because the planner rings them instead.
#243 Households marked as parents of the couple are skipped by RSVP reminders and listed on the planner's call list.
#244 The date picker starts weeks on Monday.
#245 The couple's view must never show the firm's commission on a supplier, because a bride once saw the commission on the florist.
#246 The couple's view never shows internal notes on suppliers.
#247 The couple's view shows a supplier only once it is booked, never while the couple is still comparing.
#248 When one partner marks an item as a surprise, the other partner must never see it, including its cost, which is folded into an 'other' line.
#249 On save, eslint checks only the open file, because type-aware checks on every file made it too slow.
#250 The florist's orders warn about out-of-season flowers rather than blocking them, because she can sometimes import them, and every order line needs a substitute flower.
#251 Flower quantities in orders add 10 percent spare and are rounded up to whole bunches, because the florist only sells bunches.
#252 Flower orders lock 21 days before the wedding, after which only the lead planner can change them.
#254 The planner is sent a notice two weeks before the six-month guest data deletion, so they can export anything first.

Notes from c5:
#255 The budget increases not yet approved by a couple are summed since their last approval, and the sum is checked against £250, because a planner split a 600 marquee upgrade into three lines of 200 so that none needed approval.
#256 A pending budget change that the couple does not answer within 10 days lapses and does not count as their approval.
#257 An outdoor ceremony booking cannot be saved unless an indoor room is named for it.
#258 The lead planner decides whether an outdoor ceremony switches to its indoor room, and must make that call by 8am on the day.
#259 If nobody has switched an outdoor ceremony to indoors by 8am on the day, it stays outdoors.
#260 A switch of an outdoor ceremony to indoors cannot be undone, because the chairs are already being moved.

Notes from c6:
#316 Guest names and households are deleted 18 months after the wedding date, because a couple came back for their first anniversary party and the list was gone. Until 2026-12-13: guest data was deleted six months after the wedding date.
#317 Dietary notes, meaning allergies and diet, are deleted after 30 days, since there is no reason to keep them.
#318 An early deletion requested by a couple is carried out only once their thank-you cards are marked as sent, because one couple wiped the list and then had no list to write thank-you cards from.
#319 Place cards show the guest's title if they have one, followed by the name as they typed it on the RSVP.
#320 Long names on place cards get a smaller font and are never cut or abbreviated.
#321 Place cards print a small symbol for the guest's meal choice on the back only, never on the front, because guests dislike it on the front and waiters need it to see the choice.
#322 The place card PDF is ordered by table and then seat, which saves Lotte an hour.

# derailleur

derailleur/c1a: what is printed on the paper tag hung on a bike
1. (c1) The largest thing on the tag is the weekday the job is promised for.
2. (c1) The customer's name is never printed on the tag.
3. (c1) Besides the weekday the tag shows the job number and the frame colour.
4. (c1) E-bike jobs print a second tag for the key.

derailleur/c2a: how e-bike batteries are dealt with when a bike is taken in
1. (c2) A battery with a dent, crack or swelling is not accepted, though the bike may stay.
2. (c2) A job with a battery kept overnight cannot be saved without the shelf number in the steel cabinet.
3. (c2) Customers' batteries are never charged; the shop's own battery is used for test rides.

derailleur/c2b: who can be lent a bike while theirs is in the workshop
1. (c2) A loaner is only booked if the customer's bike stays at least two nights.
2. (c2) The last free loaner is never booked and stays in the shop.
3. (c2) Customers under 16 do not get a loaner.

derailleur/c3a: when extra work found during a repair needs the customer's approval
1. (c3) Approval is needed when the new total is more than 10 percent over the agreed one.
2. (c3) Approval is also needed for more than 40 euro over, however large the job is.
3. (c1) Replacing worn brake pads never needs approval.
4. (c3) Without an answer by 15:00 only the agreed work is done and the rest is noted on the job.
A. (c1, replaced) Approval is needed when the new total is more than 15 euro over the agreed one.

derailleur/c3b: what happens to repaired bikes that their owners do not collect
1. (c3) Reminders are sent after 7 days and again after 21 days.
2. (c3) After 60 days the bike moves to the cellar and a fee of 2 euro a day starts, with nothing charged for the time before.
3. (c3) A bike is never marked donated or scrapped automatically, only by a person after a registered letter.

derailleur/c4a: how much booked work a single workshop day accepts
1. (c1) The limit is counted in estimated work time, not in number of jobs.
2. (c4) From April to September each mechanic can be booked for at most 5 hours a day.
3. (c4) From October to March the limit is 6 hours per mechanic.
4. (c4) An apprentice counts as half a mechanic.
A. (c1, replaced) Each mechanic can be booked for at most 6 hours a day all year.

derailleur/c4b: how past repairs are linked and shown for a bike
1. (c4) History is attached to the frame number, not to the customer.
2. (c4) A new owner sees earlier work but not the previous owners' names or the prices.
3. (c4) A bike without a readable number gets a code starting with DR, on a sticker under the bottom bracket.

derailleur/c5a: when and how customers are told their bike is finished
1. (c5) A message for a job finished less than 45 minutes before closing is held.
2. (c2) Held messages go out at 9:00 on the next opening day.
3. (c5) The message contains no price.
4. (c5) A customer with several bikes in gets one message when the last is done.
A. (c2, replaced) A message for a job finished after 17:30 is held.

derailleur/c5b: handling a bike that returns because a repair did not hold
1. (c5) A return within 30 days of pickup is free of charge.
2. (c5) Such a job goes to the front of the queue.
3. (c5) It is given to a different mechanic from the one who did the first repair.

derailleur/c5c: what is done with components taken off a customer's bike
1. (c5) Removed parts are kept in a bag with the job number until 14 days after pickup.
2. (c5) Chains and tyres are thrown away at once.
3. (c5) Parts under a warranty claim are kept until the supplier has answered.

derailleur/c6a: the check that must happen before a repair counts as finished
1. (c3) A test ride is required when brakes, steering or wheels were worked on.
2. (c3) The ride is done by someone other than the mechanic who did the work.
3. (c6) When only one person is on shift they may test their own work, and the receipt says 'self checked'.
4. (c6) An e-bike test ride is at least 1 km with the motor on.

derailleur/c6b: how people who drop by without a booking are served
1. (c6) Only punctures are repaired while the customer waits.
2. (c6) If two are already waiting, the next one is offered the following day.
3. (c6) A rear puncture on a hub-motor bike is never done while waiting.

Notes from c1:
#18 Blank bike tags came from the tag printer script sending the label before the printer reported ready after waking from sleep, and the script now polls the printer status with a short retry (from print_tag.py)
#19 The bike tag shows the weekday the job is promised for in very large type, like THU, because the bike rack is scanned by that weekday.
#20 The bike tag never shows the customer's surname, because customers lean over and read the tags.
#21 Frame colour is a free text field at intake and is required.
#22 E-bike jobs print two identical tags, the second marked KEY, because keys keep going walkabout.
#23 The tag printer script is named tag_printer.py, renamed from tools/print_tag.py, and the server calls it when a job is saved.
#25 Brake pad replacement never triggers the customer approval flag, because it is a safety job and nobody has ever complained about doing it without asking.
#26 The job column that holds the agreed total is named agreed_total, renamed from approved_amt.

Notes from c2:
#56 On the counter PC, npm install failed because the sqlite binding has no prebuilt binary for the Node version installed there, and pinning Node to the version in .nvmrc fixed it.
#57 An e-bike battery with any dent, crack or swelling is not taken in; the bike stays in the shop and the battery goes home with the customer.
#58 An e-bike battery kept overnight goes in the steel cabinet, and the job cannot be saved unless the shelf number is entered.
#59 The shop never charges a customer's e-bike battery; if it is flat for a test ride, the shop's own battery is used.
#60 Dates on the intake screen are shown as day.month.year, not in the American month-first format.
#61 The phone field on the intake screen accepts spaces and strips them before saving.
#62 A loaner bike may be booked only when the shop keeps the customer's bike overnight two or more nights, because one night is not enough, so the promised date must be at least two nights after drop-off.
#63 One loaner bike always stays in the shop and the last free loaner is never booked out, because it is kept for the shop's own mistakes.
#64 Customers under 16 are never given a loaner bike, because the shop does not have the sizes.

Notes from c3:
#96 A job needs customer approval when its new total exceeds the agreed total by more than 10 percent or by more than 40 euro, whichever comes first, because a 15 euro increase was too much on a 40 euro tune-up and people got angry. Until 2026-08-20: approval was required when the new total was more than 15 euro over the agreed total.
#97 If the customer has not answered by 15:00, the mechanic finishes only the agreed work and the extra items are noted on the job as recommendations.
#98 A finished job whose bike has not been picked up gets a reminder text after 7 days and another after 21 days.
#99 A finished bike not picked up within 60 days is moved to the cellar.
#100 Storage in the cellar costs the customer 2 euro per day counted from the day the bike is moved there, and nothing before that.
#101 The program must never mark a bike as donated or scrapped by itself; a person sets that status by hand after the registered letter.
#102 Job numbers are stored as integers.

Notes from c4:
#203 The planning board caps each day at 5 hours of estimated work per mechanic on shift from April through September, and at 6 hours the rest of the year, because walk-in customers take up much of the spring day. Until 2026-10-04: 6 hours per mechanic on shift every day.
#204 On the planning board an apprentice counts as half a mechanic toward the day's work cap, because Jonas cannot do 5 hours of booked work.
#205 The planning board's daily work cap is calculated in the function dayCapacity in planning.ts.
#206 A bike's service history is attached to its frame number, and after an owner change the earlier entries show only the work done and dates, never the previous owner's names or prices.
#207 A bike with no readable frame number gets a generated ID starting with DR-, which is put on a sticker under the bottom bracket.

Notes from c5:
#293 The label printer expects a single-byte code page.
#294 A ready text for a job finished later than 45 minutes before that day's closing time is held and sent at 09:00 on the next opening day. Until 2026-11-26: ready texts were held after a fixed 17:30 cutoff.
#295 Ready texts do not show a price, because a customer argued at the counter for 10 minutes over a price shown in a text after a bell had been added.
#296 The ready text states that the bike is ready, the job number and the day's closing time.
#297 A customer with several bikes in gets one ready text, sent when the last of their open jobs is finished, not one per bike.
#298 A bike returning within 30 days of pickup with the same fault opens a comeback job linked to the original job, priced at zero and placed first in the queue.
#299 A comeback job is assigned to a different mechanic than the one who did the original work, so the problem is checked with fresh eyes.
#300 The developer wants their let declarations left as let, and only variables that are never reassigned changed to const.
#301 Parts removed during a job are kept in a bag labelled with the job number until 14 days after pickup, then binned, because a leather saddle worth 120 euro was once binned while its owner wanted it back.
#302 Customers are not asked at intake whether they want replaced parts back, because they never know that at intake.
#303 Chains and tyres removed during a job are binned straight away and not kept in the old-parts bag, because they smell up the shelf.
#304 Warranty parts removed during a job are kept until the supplier answers, however long that takes, and are not binned after 14 days.

Notes from c6:
#305 On Saturdays the developer is alone on shift.
#306 When only one person is on shift, the same mechanic may enter the test ride for a job that touched brakes, steering or wheels, and the receipt must say 'self checked'. Until 2026-12-03: the test ride had to be entered by a staff member other than the one who did the work.
#307 An e-bike test ride must be at least 1 km with the motor on, because a ride around the block does not show the cutouts.
#308 Walk-in flat tyres are fixed while the customer waits only when fewer than 2 customers are already waiting; a third walk-in is told to come back tomorrow.
#309 Rear wheel punctures on hub-motor e-bikes are never fixed while the customer waits, because they take forever.

# needle

needle/c1a: which span of time a search covers when the user picks none
1. (c1) A search with no chosen range covers the last 15 minutes.
2. (c1) An empty result never widens the range by itself; a button offers to search the last 24 hours.
3. (c1) A query containing a request id covers the last 7 days unless a range was picked by hand.

needle/c1b: how stack traces that span several lines are turned into events
1. (c1) Indented lines are joined to the event above them.
2. (c1) Lines beginning with Caused by: are joined to the event above even though they are not indented.
3. (c1) A joined event is cut at 500 lines, keeping the last 20 lines of the original as well as its beginning.

needle/c2a: how the words typed into a search are matched against lines
1. (c2) Several bare words must all be present in a line.
2. (c2) Only OR written in capitals is an operator; lowercase or is an ordinary word.
3. (c2) Matching ignores case except for a quoted term containing a capital, which matches exactly.

needle/c2b: how results are ordered when a host's clock is wrong
1. (c2) A line whose own time differs from the receive time by more than 30 seconds is sorted by the receive time.
2. (c2) The line's original timestamp is kept and shown.
3. (c2) Rows ordered by receive time carry a clock icon.

needle/c3a: how the live tail behaves while lines are streaming in
1. (c1) Live tail sends at most 200 lines a second and states in the stream how many were dropped.
2. (c3) ERROR and FATAL lines are never dropped.
3. (c3) Scrolling up stops the auto-scroll and shows a count of new lines that leads back down when clicked.
4. (c3) A tail closes after 30 minutes without mouse or keyboard input.

needle/c3b: what a downloaded file of search results contains
1. (c3) An export of more than 100,000 rows is refused rather than cut short.
2. (c3) Cells that a spreadsheet would run as a formula are prefixed with an apostrophe.
3. (c3) Exported times are in UTC with a Z, although the page shows local time.

needle/c4a: what the host agent does while the server cannot be reached and after
1. (c4) The agent's spool on disk holds at most 500 MB per host.
2. (c4) While catching up each agent sends at most 1 MB a second of backlog.
3. (c4) New lines are sent before the backlog.
4. (c1) DEBUG lines are not spooled to disk while the server is unreachable.
A. (c1, replaced) The agent's spool on disk holds at most 2 GB per host.

needle/c4b: what a saved search keeps and who may change it
1. (c4) A saved search keeps a relative time range but never a fixed one.
2. (c4) A saved search is private unless its owner ticks it as shared with the team.
3. (c4) Only the owner can edit a shared search; others can save a copy.

needle/c5a: how sensitive values in log lines are hidden
1. (c2) Tokens are masked in the agent, so they never leave the host.
2. (c5) A masked value is replaced by the first 8 characters of its SHA-256, with none of its real characters.
3. (c5) Email addresses are masked too, except those on the company's own domain.
A. (c2, replaced) A masked token keeps its last 4 characters.

needle/c5b: how the server protects itself against expensive searches
1. (c5) A query is stopped after 20 seconds and returns what was found, marked as partial.
2. (c5) A person's third running query cancels their oldest one.
3. (c5) Service accounts are exempt from the two-query cap but not from the time limit.

needle/c6a: how long stored log lines are kept before removal
1. (c6) ERROR and FATAL lines are kept for 90 days.
2. (c6) DEBUG lines are kept for only 3 days.
3. (c2) Lines of other levels are kept for 30 days.
4. (c6) Nothing inside a time window held for an incident is deleted until the hold is released.
A. (c2, replaced) All lines are deleted after 30 days whatever their level.

needle/c6b: what a copied link to a search opens later
1. (c6) A copied link holds the exact start and end times rather than a relative range.
2. (c6) The link opens at the row that was selected when it was copied.
3. (c6) If that row has been deleted the page says so instead of silently showing neighbouring lines.

Notes from c1:
#73 The search page's default range is 15 minutes, because people come to it when something is broken right now.
#74 The search page never widens an empty search's time range on its own; it shows a button that searches the last 24h, which the user clicks only if they want it.
#75 A search query containing a request id (req=) defaults to a 7-day range unless a range was picked by hand, because request ids get pasted from tickets that are days old.
#76 The agent caps each event at 500 lines, keeping the first 480 and the last 20, because a past recursion bug printed 40k frames and the root cause is at the bottom.
#77 The agent joins indented lines and lines beginning with 'Caused by:' onto the event above, so a Java stack trace is not split into separate hits for each 'at' line.
#78 The project uses Go 1.25 as set in go.mod, and the CI image uses the same version.
#81 The agent does not spool DEBUG lines to disk, because they are not worth the space.
#82 When the agent's disk spool is full, it removes the oldest spooled lines.

Notes from c2:
#174 Search terms typed without operators are ANDed, and OR works as an operator only when typed in capitals, so lowercase or is treated as a plain word.
#175 The logs write the user id field either as userid or as userID, depending on the team.
#176 Search matching ignores case, except that a quoted term containing a capital letter matches exactly.
#177 The host db-3 has a clock that drifts.
#178 Log events whose own written time differs from the server receive time by more than 30 seconds are sorted by receive time, because host db-3's clock drifts.
#179 Rows whose sort time was adjusted keep their original timestamp visible and carry a clock icon so people know the time was changed.
#180 Security requires that tokens in log lines be masked before the lines are stored.
#181 Token masking runs in the agent rather than on the server, so tokens never leave the host.
#184 The /healthz endpoint is excluded from the request histogram because its requests are noise.

Notes from c3:
#194 A data race in hub.go came from reading the client map without a lock during broadcast, which go test -race flagged and a read lock fixed.
#195 The CI test step runs go test with the -race flag.
#196 The live tail stops auto-scrolling when the user scrolls up and shows an 'n new lines' pill that scrolls back to the bottom when clicked, because scrolling up to read an error during an outage kept jumping to the bottom.
#197 The live tail never drops ERROR or FATAL lines and drops lower-level lines first to hold the 200 lines a second cap, because errors were among the dropped lines during an outage. Until 2026-09-30: every line over 200 a second was dropped, errors included.
#198 The Dockerfile copies go.sum before the source so Go modules are not downloaded on every build, which brought a source-only rebuild from 4 minutes to about 50 seconds.
#199 The Docker image's final stage is a static distroless base, which takes the image from 310 MB to 28 MB.
#200 The static distroless base image includes CA certificates.
#201 The CSV export of search results is refused above 100,000 rows with a message to narrow the search, and a cut file is never handed out, because someone would count rows from it.
#202 Times in the CSV export are UTC with a Z suffix even though the page shows local time, because the files get attached to incident documents across offices.

Notes from c4:
#215 The ineffassign linter runs over the whole Go module in CI, not only on changed files, so unused assignments in unchanged files are caught too.
#216 The app server was down for 3 hours on the night before 2026-10-09, and when it came back, all agents replaying their spools at once knocked it over again.
#217 Each agent replays its spooled backlog at no more than 1 MB/s while catching up, and new live lines are sent ahead of the backlog, because the team needs to see current lines during an incident.
#218 The agent's disk spool limit is 500 MB per host, not 2 GB, because web-07 filled up its root partition; the oldest spooled lines are still dropped first when it is full. Until 2026-10-09: up to 2 GB per host.
#219 A saved search consists of a name and the search query.
#220 A saved search keeps a relative time range such as the last 1h, but a fixed date range is left out when saving, because someone saved one with fixed dates and thought the service had gone quiet.
#221 Saved searches are private by default; sharing to the team is a tick box, only the owner can edit a shared saved search, and other users get Save as copy.
#222 The saved-searches sidebar collapses below 900 px width, because at narrower widths it overlapped the table.

Notes from c5:
#223 Masked tokens are replaced by the first 8 characters of their SHA-256, with no real characters shown, so equal values still look equal, because support could not use the last four characters and security said the last four of a short token reveal half the secret. Until 2026-10-10: masked tokens kept the last four characters visible.
#224 Email addresses are masked the same way as tokens, except addresses on the company's own domain, which stay visible because the developers debug with them.
#225 The page footer shows the build's version and short commit hash.
#226 The make build passes the short commit hash into every build, because a local build read it at compile time and showed the wrong commit.
#227 Search queries stop after 20 seconds and return the hits found so far under a 'partial results' banner rather than an error, because one developer's .* query over 30 days made everyone's searches hang.
#228 Each person may run at most two search queries at once, and a third query cancels that person's oldest running query.
#229 Service accounts, such as the one the alerting cron uses, are exempt from the two-query concurrency cap but still stop at 20 seconds.
#230 Search compiles its regexp pattern once per query rather than once per segment, which removed most of the regexp compile time found in profiling.

Notes from c6:
#310 The search server's nightly retention job, which runs at 03:00, keeps ERROR and FATAL log lines for 90 days, DEBUG lines for 3 days, and all other levels for 30 days, because a postmortem needed logs from six weeks back and DEBUG logs take most of the disk. Until 2026-12-09: the retention job deleted log segments older than 30 days for all data.
#311 The search server's retention job skips any time window that someone has marked as an incident, so nothing in that window is deleted until it is released.
#312 The CI runner ran out of disk space because old build caches had piled up on it, and a prune step run before the build clears the old caches.
#313 Links copied from the search page store absolute start and end times and the selected row, because a relative range such as the last 15 minutes moves and a link pasted into a ticket then showed different results a week later.
#314 The team wants a search page link to a row that has since been deleted to say so, rather than silently showing the neighbouring rows.
#315 A search page link to a line that has since been removed shows a notice that the line has expired.

# tinter

tinter/c1a: choosing among several formulas that share one factory colour code
1. (c1) No variant is preselected; the painter has to tap one before mixing.
2. (c1) Variants are ordered by how close their model year is to the car's.
3. (c1) A variant sprayed before on the same number plate is listed first with its date.

tinter/c1b: the sticker that goes on a freshly mixed cup
1. (c1) The number plate is the large line on the label.
2. (c1) The label carries the painter's initials and no job number.
3. (c1) A mix is not saved as done until its label has printed.

tinter/c2a: keeping the toners on the mixing machine from settling
1. (c2) The stirrer runs 15 minutes at 7 and at 13 oclock.
2. (c2) Monday's first run lasts 30 minutes.
3. (c2) While a run is unconfirmed metallic colours cannot be mixed, but solid colours can.

tinter/c2b: the amount of paint the app proposes for a job
1. (c2) The amount is the sum of fixed grams for each ticked panel, such as 120 for a door.
2. (c2) Metallic colours get 30 percent extra for blending into the next panel.
3. (c2) The proposal is never below 100 g.

tinter/c3a: what the bench does when a toner is poured too heavily
1. (c3) Pearls and tinting black are recalculated from 0.1 g over.
2. (c1) Other toners are recalculated only when more than 0.3 g over.
3. (c3) If recalculating would exceed 1.5 times the planned amount, the app stops and asks for a new cup.
A. (c1, replaced) Every toner, pearls and tinting black included, is recalculated only when more than 0.3 g over.

tinter/c3b: the report on solvents that goes to the authorities
1. (c3) The report sums solvent grams per calendar month from each product's VOC value.
2. (c3) Gun cleaning thinner is entered in litres on Fridays and counted.
3. (c3) Waste sent to the recycler is subtracted only when a collection slip number is given.

tinter/c4a: turning readings from the handheld colour camera into a formula search
1. (c2) Three readings are taken and averaged.
2. (c4) If one reading differs from the others by more than dE 2, all are discarded and three new ones are asked for.
3. (c4) Metallics are compared on all three angles with the 45 degree one counting double.

tinter/c4b: what happens with paint left over in a cup
1. (c4) Only basecoat without hardener can be recorded as a leftover.
2. (c4) Amounts under 50 g are not recorded.
3. (c4) A leftover drops off the list after 6 months.
4. (c4) A leftover is offered only for the exact same variant, not merely the same colour code.

tinter/c5a: warning the painter that activated clearcoat is about to set
1. (c5) Above 25 degrees booth temperature the pot life is 30 minutes.
2. (c1) Otherwise the pot life is 45 minutes, counted from weighing in the hardener, with a beep at the end.
3. (c5) A warning beep sounds 10 minutes before the end.
A. (c1, replaced) The pot life is 45 minutes whatever the temperature.

tinter/c5b: checking a sample card before the car is painted
1. (c5) Metallic and pearl colours need an approved test card before painting, while solid colours may skip it.
2. (c5) The person who mixed the paint cannot approve the card.
3. (c5) An approved card gets a running number and a back label with code and variant.

tinter/c6a: keeping a painter's own changes to a colour recipe
1. (c2) An adjusted formula never overwrites the factory one and is stored as a separate entry under it.
2. (c6) An adjustment becomes a saved formula only after the car has left without a complaint.
3. (c6) A saved adjustment is named by colour code and what was changed.
A. (c2, replaced) A saved adjustment is named with the number plate and date.
B. (c2, replaced) An adjustment is saved as a formula as soon as it has been mixed.

tinter/c6b: preparing the middle layer of three-stage pearl paints
1. (c6) The pearl mid coat is mixed as two separate cups of half the amount each.
2. (c6) The pearl cannot be mixed until the spray card records the number of coats.
3. (c6) The two cups are labelled 1/2 and 2/2.

Notes from c1:
#5 The tablet app is an Android app built with Android Studio.
#6 Rudi enters paint colour codes into the app himself and chooses the formula from the variants it shows.
#7 The paint mixing app must not preselect any formula variant; the painter has to tap one, because a preselected variant leads to the wrong formula.
#8 The paint mixing app orders formula variants by how close their year is to the model year of the car on the job, closest first.
#9 A formula variant that was sprayed earlier on the same number plate is placed on top, showing the date it was used.
#10 The office PC has an older Python than the server needs, which made pip install fail there, so Python 3.12 is needed on that PC.
#11 The scale recalculates the other toners upward only when a painter overpours by more than 0.3 g; smaller overpours are ignored because the scale jitters.
#12 The cup label shows the number plate in large type, because painters look for it on the shelf; the job number is left off because nobody knows job numbers.
#13 The cup label includes the painter's initials.
#14 A mix is not saved as done until the printer confirms the cup label, because unlabeled cups lead to paint being thrown away.
#15 The label printer defaults to inverted orientation, so the app sets the orientation explicitly.
#16 Running python manage.py testlabel prints a sample cup label without mixing any paint; it is documented in the README under Printer.

Notes from c2:
#129 The mixing tablet drops its wifi when its screen sleeps, which causes 'connection reset' lines in the server log.
#130 Mixing toners settle in their cups if nobody stirs them, silver especially.
#131 The mixing machine's stirrer is run twice a day at 07:00 and 13:00, each run lasting 15 minutes, and the app reminds the team of each run.
#132 If a stirrer run is not confirmed, mixing metallic formulas is blocked until somebody runs and confirms it, while solid formulas are not blocked.
#133 On Mondays the first stirrer run is 30 minutes, because the toners have stood all weekend.
#134 The mixing tablet sits on the charger at the bench, and its screen stays awake only while a mix is open.
#135 Staff used to guess how much paint to mix, and about half of it was poured away.
#136 Paint amounts per panel are door 120, wing 90, bumper 150 and bonnet 250 (grams per panel), taken from the table on the wall.
#137 The suggested paint amount for a job is the sum of the panels ticked on it.
#138 Silver and other metallic formulas get 30% added on top of the suggested amount, because they need more paint to blend into the next panel.
#139 The suggested mix amount is never below 100 grams, because below that the tiny toner amounts cannot be weighed right.
#140 The two printer tests run in CI against a fake printer instead of being skipped when no printer is attached.
#141 The colour camera used on the car exports a small XML file over USB, which the app imports to search for the nearest formulas.
#142 The colour camera import takes three readings and averages them before searching, because a single reading is unreliable.
#143 Rudi adjusts paint formulas by eye, for example adding a bit of yellow, and those adjustments were getting lost every time.
#145 Each adjusted formula entry is named with the car's number plate and the date.

Notes from c3:
#185 Dates on the job list, like those on the intake screen, are shown as day.month.year and not in the American month-first format.
#186 The app's user interface is in English, so German labels such as Kunde are not used.
#187 When a scale recalculation would take a mix above 1.5 times its planned weight, the app stops and asks for a new cup, because a 100 g mix had grown to 260 g from repeated overpours of white.
#188 The scale's overpour threshold for pearls and tinting black is 0.1 g, because 0.3 g is too coarse for their tiny amounts.
#189 Server tests took 40 s because each test rebuilt the database, and after they were changed to share one database and roll back after each test they take 6 s.
#190 The environment office's solvent report covers each calendar month and lists solvent in grams, calculated from each product's VOC value.
#191 Gun cleaning thinner counts toward the monthly solvent total, is not part of any mix, and is entered in litres every Friday.
#192 Waste thinner sent to the recycler is subtracted from the monthly solvent total only when a collection slip number is entered.
#193 The PDF reports are made with the ReportLab library, which was already in the project's requirements.

Notes from c4:
#261 The bench buttons of the paint mixing app are at least 64 dp high so that painters can press them while wearing gloves.
#262 Metallic colours are matched on all three colour camera angles, with the 45 degree reading counted twice because that is what people see.
#263 When one of the three colour camera readings differs from the other two by more than dE 2, all three are discarded and new readings are requested, because averaging hid a reading taken on a dent.
#264 Only basecoat without hardener can be recorded as a leftover and weighed back in; anything mixed with hardener goes in the bin.
#265 Leftovers under 50 g are not kept, and a kept leftover drops off the list after six months.
#266 A kept leftover is offered only when the exact formula variant matches, not merely the same colour code.

Notes from c5:
#267 The mixing tablet takes its time from the server and syncs it again on every wifi reconnect, because its clock had been set to manual time and was an hour off.
#268 The paint booth has a temperature sensor that the mixing app can read.
#269 The clear coat pot-life timer is 30 minutes when the booth is above 25 degrees and 45 minutes otherwise, because heat shortens pot life. Until 2026-11-12: the clear coat timer was always 45 minutes.
#270 The tablet gives a single warning beep ten minutes before the clear coat timer expires, because the end beep alone came too late.
#271 A spray test card must be approved before painting metallic and pearl colours, while solid colours may skip it.
#272 The person who mixed a paint cannot approve its spray test card, so a second person checks it.
#273 Approved spray test cards are kept in the drawer with a running number, and each gets a small label on the back showing its colour code and formula variant.
#274 The scale heartbeat is logged at debug level, because it was spamming the log.

Notes from c6:
#323 The tinter service did not start after a power cut because it was not enabled at boot, and it is now enabled to start at boot.
#324 The tinter service's state is shown by systemctl status tinter, and its log by journalctl -u tinter.
#325 Rudi's adjusted paint formulas stay on the job until the car is handed over without a complaint, and only then are saved as new entries beneath the factory formula, which is never overwritten. Until 2026-12-15: adjusted formulas were saved as new entries immediately.
#326 Adjusted paint formula entries are named by colour code plus the toners that were raised or lowered, for example LY7W +yellow, because number plates mean nothing next year.
#327 Tri-coat pearl paint is a white pearl base, then pearl layers, then clear.
#328 Tri-coat pearl jobs are handled as two mixes linked to one job.
#329 The pearl mid coat of a tri-coat job is always mixed as two separate cups of half each, because the second cup is not settled when the painter reaches it.
#330 The number of pearl coats comes from the spray test card, and the pearl is never mixed when the card has no coat count.
#331 The two mid-coat pearl cups should be labelled 1/2 and 2/2.
#332 The paint mixing app and its server were set to version 1.9 on 2026-12-15.

# waymark

waymark/c1a: how several reports of the same damage on a path are handled
1. (c1) Reports of the same damage kind within 25 m along the same path are merged automatically.
2. (c1) The oldest report keeps its number and the photos of later ones are added to it.
3. (c1) Reports of fallen trees are never merged automatically.

waymark/c2a: when a planned work party goes ahead or is called off
1. (c2) Sign-up for a work party closes 48 hours before it.
2. (c2) A party with fewer than three people at that time is cancelled and those signed up are told.
3. (c2) A party with chainsaw work is cancelled if no holder of a saw certificate has signed up, however many come.

waymark/c2b: which colour a newly marked path is given for its blazes
1. (c2) Two paths that meet never have the same colour.
2. (c2) Yellow is used only for links shorter than 3 km.
3. (c2) A path's colour never changes once it has been on a printed sheet.

waymark/c3a: how a closed path appears to people planning a walk
1. (c1) A closure stays in force past its end date until a warden confirms that the path is open.
2. (c3) A closed path stays on the map, drawn dashed, and is not removed.
3. (c3) The detour is shown next to the closed path.
A. (c1, replaced) A closed path is removed from the route planner and not shown at all.

waymark/c3b: how the phone app sends a report with photos
1. (c3) The report text is sent at once on any network with a 200 px thumbnail.
2. (c3) The full photos are uploaded only over wifi.
3. (c3) The original stays on the phone for 30 days after the server has confirmed it.

waymark/c4a: when a marked path comes up for its next inspection
1. (c2) An inspection counts only if the path was walked in both directions.
2. (c4) Paths above 1500 m are due only between 15 June and 30 September.
3. (c4) Other paths are due nine months after their last inspection.
4. (c4) Overdue paths are put at the top of the warden's list and no mail is sent.
A. (c2, replaced) Every path is due twelve months after its last inspection.

waymark/c4b: the report of volunteer time that goes to the county
1. (c4) The report year runs from 1 April to 31 March.
2. (c4) Travel time is counted up to at most one hour each way.
3. (c4) Children under 14 are left out of the report entirely.
4. (c4) Hours are rounded to quarter hours.

waymark/c4c: lending out the tools from the club's shed
1. (c4) A tool taken home is due back after 14 days.
2. (c4) Chainsaws are never taken home and go out only to a work party.
3. (c4) A tool returned broken cannot be lent until the tool keeper clears it.

waymark/c5a: planning work in places where birds are breeding
1. (c3) No work with power tools can be scheduled in a nesting zone from 1 March to 31 July.
2. (c3) Only the club chair can override the block, not a warden.
3. (c5) Hand work in a zone during the season is allowed for at most four people.
4. (c5) Zone outlines come from the county file and are never edited by hand.

waymark/c5b: what goes on the map sheets sold on paper
1. (c5) The sheets are exported at a scale of 1:25000.
2. (c5) Each blaze colour is also marked by a letter so black and white copies can be read.
3. (c5) Only closures lasting more than 30 days are printed.
4. (c5) Every sheet shows the date of the data, not the date of printing.

waymark/c6a: saving where a signpost stands using the phone
1. (c4) A position that a warden has checked is never overwritten from a phone.
2. (c6) The position is the average of 30 seconds of fixes.
3. (c6) A position with accuracy between 10 and 20 m is saved and marked as rough.
4. (c6) A position with accuracy worse than 20 m is refused.
A. (c4, replaced) A position with accuracy worse than 10 m is refused.

waymark/c6b: telling the people whose land a crew will work on
1. (c6) The notice goes out ten days before the work.
2. (c6) For the estate forest the notice goes to the district forester and not to the owner.
3. (c6) Repainting blazes needs no notice.
4. (c6) If an owner refuses, no work party can be scheduled on that stretch.

Notes from c1:
#28 The .gitignore has an exception for the testdata folder so that testdata/ridge.gpx is committed, because TestParseGpx needs that file on a clean checkout.
#29 Damage reports of the same kind lying within 25 m of each other along the same path are merged, the oldest report keeping its number and the later photos being attached to it.
#30 Fallen-tree reports are never merged automatically, because after a storm two trunks 10 m apart may need separate work and the saw crew brings fuel for only one.
#31 A warden can still join fallen-tree reports together by hand, since they are excluded from the automatic merge.
#33 The end date of a path closure is only an estimate.
#34 A path closure ends only when a warden has visited and confirmed the path is open, never just because its end date has passed.

Notes from c2:
#49 The project's Gradle dependencies are pinned to fixed versions rather than dynamic plus versions, because dynamic versions made every Gradle sync check the repository and take about 6 minutes.
#50 Sign-up for a work party closes 48 hours before the party, and a party with fewer than three sign-ups at that point is cancelled and everyone on the list is told.
#51 A work party with chainsaw work is cancelled at the 48-hour mark unless someone holding a saw ticket is signed up, regardless of how many people sign up.
#53 Two paths that meet must never share a colour, because a new mill path in red crossing the red ridge path led people to follow the wrong one.
#54 Yellow is used only for links shorter than 3 km.
#55 A path's colour never changes once the path has appeared on a printed sheet, because old maps stay in circulation for years.

Notes from c3:
#66 A report posts to the server immediately with a 200 px thumbnail over any network, and the full-size photos are queued until the phone is on wifi, because the valley has a weak signal and uploads of full photos made reports hang and time out.
#67 The phone keeps the local original of each photo for 30 days after the server confirms receipt, then removes it, because a bridge photo was once lost to a bad upload.
#68 Closed paths stay visible in the route planner, drawn dashed with the detour alongside, and routes are still led along the detour, because people who could not see a closure went to other maps and walked into rockfall. Until 2026-08-07: closed paths were removed from the route planner and not shown to users.
#69 The render_tiles.py script caches reprojected contour lines per zoom level, so a full run takes 4 minutes instead of 13.
#70 The nesting zones are supplied by the county as a geopackage file and imported into the project.
#71 Work parties with power tools inside a nesting zone between 1 March and 31 July cannot be scheduled, and only the chair can override this, not wardens, because a saw crew once worked under an eagle owl in April 2026.
#72 The warden's map shows the nesting zone boundaries so that they can be seen while planning work parties.

Notes from c4:
#83 Paths over 1500 m are due for inspection only between 15 June and 30 September each year, not before, because they are under snow until June.
#84 Paths at or below 1500 m are due for inspection 9 months after their last inspection, not 12, because vegetation grows over faster than expected. Until 2026-08-17: every path due 12 months after its last inspection.
#85 The project uses PostGIS geometry in a metric projection, so distances come out in metres.
#86 The county's volunteer year runs from 1 April to 31 March.
#87 For the county's volunteer hours, travel counts but is capped at one hour each way.
#88 Volunteers under 14 are left out of the county's volunteer hours because of an insurance rule.
#89 Each person's volunteer hours are rounded to the nearest quarter hour before summing, because the county sent back last year's report with a value of 3.1666.
#90 The volunteer hours CSV is written as UTF-8 with a byte order mark so that Excel opens umlauts correctly.
#92 A position already checked by a warden is locked, so a phone never overwrites it.
#93 The 'context canceled' log lines come from phones dropping the connection mid-request, so they are logged at debug level.
#94 Take-home tool loans are due back after 14 days.
#95 A tool returned as damaged cannot be lent again until the tool keeper clears it.

Notes from c5:
#104 The project pins the ruff version, because a newer ruff release turned on import sorting and made CI red on the map scripts.
#105 The nesting-zone check blocks power tools only, not hand tools.
#106 Hand-tool work parties inside a nesting zone during the nesting season are limited to four sign-ups, because the ranger insists.
#107 The tools box on the work party form starts unticked, because the nesting-zone check blocks only power tools.
#108 Nesting zone outlines come from the county file and nobody edits them by hand.
#109 The zone layer in the admin is read-only and changes only when a new county file is imported.
#110 The shop wants the new printed map sheets by March.
#111 Printed map sheets are exported at 1:25000.
#112 Each blaze colour on the printed map sheets has a letter printed next to it, because the shop photocopies the sheets in black and white.
#113 Closures expected to last 30 days or less are left off the printed map sheets, because short ones are over before the map is sold.
#114 The map script bundles its legend font file, because the named font is not installed on the build machine and the script otherwise falls back to a default font.
#115 Every printed map sheet shows the date its data was read from the database, not the print date.

Notes from c6:
#231 Signpost positions are averaged over 30 seconds of fixes, and a result with an accuracy of 10 to 20 m is saved but marked rough, while a result worse than 20 m is refused. Until 2026-10-11: fixes with an accuracy worse than 10 m refused.
#232 Rough position fixes are shown on the warden's map with a hollow pin.
#233 Moving the offline map tiles out of the app and downloading them on first start, which would bring the APK from about 90 MB to about 15 MB, was proposed and turned down for now, so the tiles stay bundled.
#234 A farmer complained furiously after a work crew walked into his meadow with no warning, which led to landowner notices being planned for work parties.
#235 A landowner is sent a notice ten days before a work party is planned on their land.
#236 For estate forest land the landowner notice is addressed to the district forester rather than the owner, because the owners never read it.
#237 Work parties whose only job is repainting blazes send no landowner notice, because there is a standing permission for blaze repainting.
#238 A landowner's recorded refusal blocks scheduling of work parties on that owner's stretch of path.
#239 A date test failed only after midnight because today's date was built in UTC and compared with a local date, and pinning the clock in the test fixed it.
