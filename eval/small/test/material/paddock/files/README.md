# paddock

The office book of a small riding school: who rides which horse when, what it
costs, and what the yard has to keep an eye on.

## Modules

- `src/horses.js`: the horses, what they can carry and whether they can take a lesson.
- `src/schedule.js`: arenas, instructors, weather and lesson times.
- `src/bookings.js`: booking, cancelling and the waiting list.
- `src/fees.js`: lesson prices and the monthly bill.
- `src/cards.js`: the ten-ride card.

## Data

A booking has `id`, `rider`, `horse`, `date` (`YYYY-MM-DD`), `start` (`HH:MM`),
`minutes`, `kind` (`private`, `group`, `jumping`, `leadrein`) and `paidBy`
(`money` or `card`). A lesson is an hour unless `data/school.json` or the code
says otherwise.

A rider has `name`, `level` (`beginner`, `novice`, `experienced`) and `weight`
in kg. The horses are in `data/horses.json`, the yard's settings and closed
days in `data/school.json`.

## Tests

    node --test
