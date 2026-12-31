# pennant

Race results and series standings for Alder Reach Sailing Club.

The race officer types in who finished and when. pennant corrects the
times by class yardstick, gives each boat her points and adds the races up
into a series table that goes on the clubhouse board.

## Layout

    pennant/handicap.py   clock times and yardstick correction
    pennant/race.py       finishing order and points for one race
    pennant/series.py     series table, dropped races, ties
    pennant/report.py     text for the board and the junior trophy
    data/boats.json       the club fleet and class yardsticks
    data/series.json      the series of the season

## Scoring

Low points. First place scores 1, second 2 and so on. A boat with one of
the codes DNC, DNS, DNF, RET or DSQ scores one more than the number of
boats entered in the series.

## Series

Each entry in `data/series.json` says when races are dropped, as pairs of
(races sailed, races dropped). The spring Sunday series, for one:

| races sailed | races dropped |
|---|---|
| 1 to 4 | 0 |
| 5 to 8 | 1 |
| 9 or more | 2 |

## Tests

    python3 -m unittest
