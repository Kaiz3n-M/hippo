# lodestar

Night planning for the club telescope: what can be imaged, in which order,
with which filters, and what the frames are called afterwards.

## Modules

- `lodestar/sky.py`: altitude, azimuth, hour angle, transit, angular distance.
- `lodestar/planner.py`: lays targets into a night and lists variable stars.
- `lodestar/frames.py`: exposure length, frames per filter, file names.
- `lodestar/log.py`: reads the observing log.

## Data

`data/targets.csv` is the club's target list. `exposure_s` is the sub length
each target is normally imaged at, `minutes` is the time it asks for in one
night, and a lower `priority` number is placed first.

`data/site.json` holds the position of the dome and the general altitude limit.

## Planning a night

    from datetime import datetime, timezone
    from lodestar import planner

    targets = planner.load_targets("data/targets.csv")
    site = planner.load_site("data/site.json")
    start = datetime(2026, 3, 14, 19, 30, tzinfo=timezone.utc)
    end = datetime(2026, 3, 15, 2, 0, tzinfo=timezone.utc)
    for block in planner.plan_night(targets, site, start, end):
        print(block["target"], block["start"], block["end"])

All times are UTC. The log records each observation with a quality of `ok`,
`cloud` or `uncertain`.

## Tests

    python3 -m unittest
