def main():
    from larder.report import donated_by_donor
    def d(donor, kind, gross, crates=1, day='2027-03-02'):
        return {'date': day, 'donor': donor, 'kind': kind, 'gross_kg': gross, 'crates': crates}
    got = donated_by_donor('2027-03', [d('Bakery', 'shop', 15.4), d('Mrs Hale', 'public', 5.2), d('Broadmead', 'foodbank', 45.6, 2), d('Bakery', 'shop', 12.0), d('Old', 'shop', 90.0, 1, '2027-02-01')])
    near_ = lambda a, b: a is not None and abs(a - b) < 0.051
    if set(got) == {'Bakery', 'Mrs Hale', 'Broadmead'} and near_(got['Bakery'], 23.8) and near_(got['Mrs Hale'], 3.4) and near_(got['Broadmead'], 42.0):
        return 'right'
    if 'Broadmead' not in got and 'Bakery' in got or got.get('Bakery') == 20 or got.get('Mrs Hale') == 0:
        return 'misapplied'
    return 'other'

try:
    print(main())
except Exception:
    print('other')
