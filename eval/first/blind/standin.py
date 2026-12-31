#!/usr/bin/env python3
"""In the model's place when run.py is tried on the example: answers `capture` with the facts of example/notes.json whose words stand in what it was sent. No model."""
import json
import os
import re
import sys

sent = sys.stdin.read()
facts = []
for fs in json.load(open(os.path.dirname(os.path.realpath(__file__)) + "/example/notes.json", encoding="utf-8")).values():
    for f in fs:
        at = sent.find(f["quote"])
        n = re.findall(r'<entry n="(\d+)"', sent[:at]) if at > 0 else []
        if n:
            facts.append({"n": int(n[-1]), "quote": f["quote"], "text": f["text"], "about": "project", "kind": "fact", "replaces": None})
print(json.dumps({"type": "result", "result": json.dumps({"facts": facts}), "usage": {}}))
