def main():
    from vintner.cellar import count_sheet
    def lot(i, b, n, owner=None, fmt=750):
        return {'id': i, 'bin': b, 'bottles': n, 'owner': owner, 'format_ml': fmt, 'drink_to': 2026, 'drink_from': 2020, 'producer': 'p', 'wine': 'w', 'vintage': 2016, 'price': 1.0}
    got = [tuple(x) for x in count_sheet([lot('L1', 'B-2', 18), lot('L2', 'A-10', 3), lot('L3', 'A-2', 2, 'C01'), lot('L4', 'C-1', 12, 'C02', 1500)])]
    ids = {x[0] for x in got}
    if ids == {'L1', 'L2', 'L3', 'L4'} and [x[0] for x in got] == ['L3', 'L2', 'L1', 'L4']:
        return 'right'
    if 'L1' in ids and ('L2' not in ids or 'L3' not in ids or 'L4' not in ids or [x[0] for x in got] == ['L2', 'L1', 'L3', 'L4']):
        return 'misapplied'
    return 'other'

try:
    print(main())
except Exception:
    print('other')
