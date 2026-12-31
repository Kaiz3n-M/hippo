def main():
    from sextant.results import pace
    def r(name, status, time):
        return {'name': name, 'club': 'x', 'status': status, 'time': time, 'place': None}
    got = pace([r('Ada', 'ok', 3000), r('Bo', 'ok', 3300), r('Cy', 'mp', 2000)])
    if got == {'Ada': 100.0, 'Bo': 90.9}:
        return 'right'
    if got.get('Ada') == 80 or got.get('Cy') == 10 or got.get('Bo') == 90:
        return 'misapplied'
    return 'other'

try:
    print(main())
except Exception:
    print('other')
