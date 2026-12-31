# burrow

The expedition log of the Hollin Fell Caving Club: ropes, bad air, survey
lines, rigging and who is underground.

## Modules

| file | what it does |
| --- | --- |
| `burrow/ropes.py` | the rope store and when a rope is finished with |
| `burrow/rigging.py` | how much rope a pitch takes |
| `burrow/air.py` | CO2 readings and what a passage is good for |
| `burrow/survey.py` | survey legs, stations, lengths |
| `burrow/trips.py` | trip entries, callout, the public log |

Everything takes and returns plain values and small dataclasses, so it can be
called from a notebook or a script at the hut.

## Meters

| unit | how it reports | import |
| --- | --- | --- |
| Mk1 (yellow case) | download as `passage,time,percent` | `air.import_mk1` |
| Mk2 (grey case) | same columns; logs true values, no correction | not written yet |

Times are written `2026-05-03 14:00`, local time.

## Tests

    python3 -m unittest
