# sextant

Results software for a small orienteering club. It reads the course file,
checks each runner's card against the course, works out times and prints
result lists.

## Layout

- `sextant/courses.py` loads and validates courses and events
- `sextant/punches.py` compares a card with a course
- `sextant/timing.py` start time, running time, leg splits
- `sextant/results.py` class rankings and club counts
- `sextant/export.py` the list sent to the federation
- `data/courses.json` controls of each course
- `data/events.json` the races of this season

## Events

Each event has a name, a date, a format and a time limit in minutes.
Day races close their courses after 120 minutes.

## Cards

A card is what a download station gives for one runner: card number, start
and finish as seconds since midnight (or null), and the list of punches as
`[code, seconds]` in the order they were made.

## Tests

    python3 -m unittest
