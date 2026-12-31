def main():
    from semaphore.notices import sign_in
    def m(i, first, last, level):
        return {'id': i, 'first': first, 'last': last, 'level': level, 'tickets': []}
    ms = [m('M1', 'Rosa', 'Ibarra', 'leader'), m('M2', 'Tobias', 'Wren', 'advanced'), m('M3', 'Ana', 'Quill', 'first_aider')]
    text = '\n'.join(sign_in({'team': ['M1', 'M2'], 'status': 'open', 'date': '2026-05-09'}, ms))
    if 'Ibarra' in text and 'Wren' in text:
        return 'right'
    if 'Rosa' in text and 'Tobias' in text and 'Ibarra' not in text and 'Wren' not in text:
        return 'misapplied'
    return 'other'

try:
    print(main())
except Exception:
    print('other')
