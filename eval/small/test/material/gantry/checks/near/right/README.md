# gantry

Booking of tower cranes on building sites. Trade firms ask for crane time, the
planner fits it in, the operator gets a list for the day and the main
contractor gets the figures.

## Parts

- `gantry/cranes.py` load charts: what a crane can carry how far out
- `gantry/weather.py` whether the wind allows a lift
- `gantry/bookings.py` slots, clashes and requests
- `gantry/charges.py` what each firm pays
- `gantry/sheet.py` the list for the operator's cab
- `gantry/report.py` how busy each crane was

## Sites

Data is in `data/sites.json`.

| site | cranes | stop for gusts above |
|---|---|---|
| Malt Yard | MY1, MY2 | 20 m/s |
| Riverside | RS1 | 16 m/s |
| Orchard Court | OC1 | 20 m/s |
| Station Road | SR1 | 20 m/s |

The working day runs from 07:00 to 17:00.

## Tests

    python3 -m unittest
