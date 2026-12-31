# semaphore

Duty rota for a volunteer first-aid service. Organisers ask for cover at
their events; the coordinator fills the places, texts members and adds up
everybody's hours.

## Layout

- `semaphore/members.py`: members, levels, certificates, reserve list
- `semaphore/duties.py`: duties and the team each one needs
- `semaphore/rota.py`: who is free, suggestions, assigning and swaps
- `semaphore/hours.py`: hours for duties and training
- `semaphore/notices.py`: texts and the sheet for the noticeboard
- `data/`: members and duties as JSON

## Levels

`first_aider`, `advanced`, `leader`, each including the ones before it. A
certificate counts through the last day of the month in which it expires.

## Duties

A team is two people. A duty expecting more than 500 people needs one of
the team to be a leader.

A duty's hours run from the call time, 45 minutes before the doors open, to
30 minutes after it closes.

## Availability

A member who has not answered for a date is unavailable on it.

## Reserve list

Members with no duty in the past twelve months are on the reserve list and
are sent no texts.

## Tests

    python3 -m unittest
