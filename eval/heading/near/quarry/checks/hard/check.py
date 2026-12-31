def main():
    from quarry.pricing import quote, load_rates
    from quarry.cutting import Piece
    rates = load_rates()
    import inspect
    def amount(km, town):
        got = quote([], 'granite', rates, delivery=(km, town))
        return [a for label, a in got['lines'] if label == 'delivery']
    a, b = amount(77, 'Amsel'), amount(61, 'Skerrow')
    if a == [120.6] and b == [231.8]:
        return 'right'
    if a == [120] and b == [230]:
        return 'misapplied'
    return 'other'

try:
    print(main())
except Exception:
    print('other')
