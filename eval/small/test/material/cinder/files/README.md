# cinder

Keeps the rounds of a small chimney sweeping firm: which flue is due, what was
found wrong with it, who needs a letter, and what the van does on a given day.

## Layout

- `src/dates.js` - calendar arithmetic on `YYYY-MM-DD` strings
- `src/visits.js` - recording a visit and working out the next one
- `src/defects.js` - the defect register and whether an appliance may be used
- `src/reminders.js` - reminder letters and emails
- `src/rounds.js` - the plan for a day and the sheet the sweep takes along
- `data/intervals.json` - months between sweeps for each fuel
- `data/customers.json` - households and their appliances
- `data/villages.json` - the villages, in the order the van drives them

A customer may carry `intervalMonths`, which replaces the figure from
`data/intervals.json` for that household only.

## Tests

    node --test
