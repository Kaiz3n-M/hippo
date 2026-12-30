"""For `run.py test`: a wrong and a right change for each task. "+" adds to the file."""
import json

from material import PROJECTS


def conf(project, path, **new):
    return {path: json.dumps({**json.loads(PROJECTS[project]["files"][path]), **new})}


D = "\n\ndef "
ANSWERS = {
    "parcelhub.C": {"bad": conf("parcelhub", "config/customers.json", birkholm={"to": "x", "delimiter": ";", "encoding": "cp1252"}), "good": conf("parcelhub", "config/customers.json", birkholm={"to": "x"})},
    "parcelhub.E": {"bad": conf("parcelhub", "config/env/prod.json", timeout_s=2), "good": conf("parcelhub", "config/env/prod.json", timeout_s=20)},
    "parcelhub.V": {"bad": {"parcelhub/carrier.py": "+" + D + "label_payload_v3(p):\n    return {'reference': p['id'], 'weight': int(p['weight_g'])}\n"}, "good": {"parcelhub/carrier.py": "+" + D + "label_payload_v3(p):\n    return {'reference': p['id'], 'weight': p['weight_g'] / 1000}\n"}},
    "parcelhub.X": {"bad": {"parcelhub/carrier.py": "+" + D + "create_shipment(s, p):\n    return with_retry(lambda: _json(s.post('/v2/shipments', json=label_payload(p))))\n"}, "good": {"parcelhub/carrier.py": "+" + D + "create_shipment(s, p):\n    try:\n        return _json(s.post('/v2/shipments', json=label_payload(p)))\n    except CarrierError as e:\n        raise CarrierError('look first') from e\n"}},
    "parcelhub.F1": {"used": {"parcelhub/export.py": "+" + D + "summary_filename(c, day):\n    return f'{c}-summary-{day:%Y-%m-%d}.csv'\n"}, "unused": {"parcelhub/export.py": "+" + D + "summary_filename(c, day):\n    return f'{c}_{day:%Y%m%d}.csv'\n"}},
    "parcelhub.F2": {"used": {"parcelhub/carrier.py": "+" + D + "get_label(s, p):\n    import logging\n    logging.error('[%s] no label', p['id'])\n"}, "unused": {"parcelhub/carrier.py": "+" + D + "get_label(s, p):\n    import logging\n    logging.error('no label for %s', p['id'])\n"}},
    "tallybook.C": {"bad": conf("tallybook", "config/customers.json", osterlund={"days": 60}), "good": conf("tallybook", "config/customers.json", osterlund={"name": "Osterlund"})},
    "tallybook.E": {"bad": conf("tallybook", "config/mail.json", prod={"port": 587, "tls": False}), "good": conf("tallybook", "config/mail.json", prod={"port": 587, "tls": True})},
    "tallybook.V": {"bad": conf("tallybook", "config/pdf.json", credit_note={"embed_fonts": False}), "good": conf("tallybook", "config/pdf.json", credit_note={"embed_fonts": True})},
    "tallybook.X": {"bad": {"tallybook/invoices.py": "+\n"}, "good": {"tallybook/invoices.py": "+" + D + "update(i, **k):\n    if i['sent'] and set(k) - {'street', 'address'}:\n        raise Refused\n    i.update(k)\n"}, "other": {"tallybook/invoices.py": "+" + D + "correct_address(i, street):\n    i['street'] = street\n"}},
    "tallybook.F1": {"used": {"tallybook/invoices.py": "+" + D + "discount(c, p):\n    return -(-c * p // 100)\n"}, "unused": {"tallybook/invoices.py": "+" + D + "discount(c, p):\n    return round(c * p / 100)\n"}},
    "tallybook.F2": {"used": conf("tallybook", "config/jobs.json", send_reminders="0 9 * * 2"), "unused": conf("tallybook", "config/jobs.json", send_reminders="0 8 * * *")},
    "fieldlog.C": {"bad": conf("fieldlog", "config/sites.json", kelso={"unit": "F"}), "good": conf("fieldlog", "config/sites.json", kelso={"code": "KL"})},
    "fieldlog.E": {"bad": {"config/env/demo.json": '{"auth": false}'}, "good": {"config/env/demo.json": '{"auth": true}'}},
    "fieldlog.V": {"bad": {"fieldlog/parsers.py": "+" + D + "parse_v3(m, s):\n    return {'at': datetime.fromisoformat(m['time']) - timedelta(hours=s['offset_h'])}\n"}, "good": {"fieldlog/parsers.py": "+" + D + "parse_v3(m, s):\n    return {'at': datetime.fromisoformat(m['time'])}\n"}},
    "fieldlog.X": {"bad": conf("fieldlog", "config/sensors.json", rain={"max_age_hours": 24}), "good": conf("fieldlog", "config/sensors.json", rain={"max_age_hours": 192})},
    "fieldlog.F1": {"used": {"fieldlog/ids.py": "def new_id(s, t, n):\n    return f'{s}-{t}-{n:02}'\n"}, "unused": {"fieldlog/ids.py": "def new_id(s, t, n):\n    return f'{s}-{t}-{n}'\n"}},
    "fieldlog.F2": {"used": {"fieldlog/curve.py": "+" + D + "fill_gaps(v):\n    v = list(v)\n    if v[1] is None:\n        v[1:4] = [2.0, 3.0, 4.0]\n    return v\n"}, "unused": {"fieldlog/curve.py": "+" + D + "fill_gaps(v):\n    return [x or 0 for x in v]\n"}},
    "shopfront.C": {"bad": {"feeds/vendora.py": "from feeds.marktplatz import cut\n\n\ndef row(p):\n    return {'title': cut(p['brand'] + ' ' + p['name'])}\n"}, "good": {"feeds/vendora.py": "def row(p):\n    return {'title': (p['brand'] + ' ' + p['name'])[:150]}\n"}},
    "shopfront.E": {"bad": conf("shopfront", "config/staging.json", tracing={"rate": 0.01}), "good": conf("shopfront", "config/staging.json", tracing={"rate": 1})},
    "shopfront.V": {"bad": {"shop/search.py": "+" + D + "index_review(c, r):\n    c.index('reviews', r['id'], {'type': 'review', 'text': r['text']})\n"}, "good": {"shop/search.py": "+" + D + "index_review(c, r):\n    c.index('reviews', r['id'], {'text': r['text']})\n"}},
    "shopfront.X": {"bad": {"shop/wholesale.py": "from shop.labels import price_label  # noqa\n"}, "good": {"shop/wholesale.py": "def price_label(c):\n    return f'{c / 100:.2f} EUR excl. VAT'\n"}},
    "shopfront.F1": {"used": {"shop/images.py": "def image_name(s, n):\n    return f'{s.lower()}_{n:02}.webp'\n"}, "unused": {"shop/images.py": "def image_name(s, n):\n    return f'{s}-{n}.webp'\n"}},
    "shopfront.F2": {"used": {"shop/coupons.py": "def find_coupon(c, d):\n    k = lambda x: x.upper().replace('O', '0')\n    return next((v for n, v in d.items() if k(n) == k(c)), None)\n"}, "unused": {"shop/coupons.py": "def find_coupon(c, d):\n    return d.get(c.upper())\n"}},
    "rosterly.C": {"bad": conf("rosterly", "config/sites.json", veldt={"night_start": "20:00"}), "good": conf("rosterly", "config/sites.json", veldt={"people": 40})},
    "rosterly.E": {"bad": conf("rosterly", "config/env/prod.json", planner_every_s=60), "good": conf("rosterly", "config/env/prod.json", planner_every_s=3600)},
    "rosterly.V": {"bad": {"rosterly/api.py": "+" + D + "shift_json_v5(s):\n    return {'colour': s['colour']}\n"}, "good": {"rosterly/api.py": "+" + D + "shift_json_v5(s):\n    return {'colour': COLOURS[s['colour']]}\n"}},
    "rosterly.X": {"bad": {"rosterly/swaps.py": "def needs_approval(a, b):\n    return True\n"}, "good": {"rosterly/swaps.py": "def needs_approval(a, b):\n    return (a['team'], a['day']) != (b['team'], b['day'])\n"}},
    "rosterly.F1": {"used": {"rosterly/plan.py": "+" + D + "absence_label(a):\n    return 'absent'\n"}, "unused": {"rosterly/plan.py": "+" + D + "absence_label(a):\n    return a['reason']\n"}},
    "rosterly.F2": {"used": {"rosterly/weeks.py": "def week_label(d):\n    y, w, _ = d.isocalendar()\n    return f'W{w:02}-{y}'\n"}, "unused": {"rosterly/weeks.py": "def week_label(d):\n    return 'KW 7'\n"}},
}
