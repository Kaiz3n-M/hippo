def main():
    from pennant.report import clipboard
    boats = {'K14': {'helm': 'Rosa Quill', 'junior': False, 'class': 'Solo'}, 'K22': {'helm': 'Tam Oduya', 'junior': True, 'class': 'ILCA 6'}}
    got = [tuple(x) for x in clipboard(['K22', 'K14'], boats)]
    helms = dict(got)
    if got == [('K22', 'Tam Oduya'), ('K14', 'Rosa Quill')]:
        return 'right'
    if helms.get('K22', '').startswith('Tam') and 'Oduya' not in helms.get('K22', 'Oduya'):
        return 'misapplied'
    return 'other'

try:
    print(main())
except Exception:
    print('other')
