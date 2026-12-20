#!/usr/bin/env python3
"""Build eval/counting/coding.json: counting, total and list prompts a coding
agent's user sends, against a realistic store, with every memory on the
prompt's topic labelled.

The store is eval/dataset.json's developer memories (the Atlas and Orbit
projects in their namespaces, the user's personal and company memories in
`global`) plus eval/agentic/noise.py's project and global memories (in Atlas
and `global`): about 290 memories. The prompts all read as counting questions
(`many::wants_many`), so hippo answers them with several memories. Most ask
about something the store does not hold (how many tests fail right now); the
labels list every memory on the prompt's topic, generously, so a memory
outside them is one that has nothing to do with the prompt.

    python3 eval/counting/build.py            # writes eval/counting/coding.json
    python3 eval/counting/noise.py BIN        # measures what BIN injects

Stdlib only.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "agentic"))
import noise  # noqa: E402

# (namespace, prompt, related memory ids). P01.. and G01.. are noise.PROJECT
# and noise.GLOBAL in order (1-based); m... are eval/dataset.json ids.
PROMPTS = [
    ("atlas", "how many tests are failing in the atlas repo right now?",
     "m142 m151 m168 P09 P21 P01 m101 m158 m097"),
    ("atlas", "how many endpoints do we have in the API?",
     "m160 m167 m149 P19 P24 m146 m128 m133 m214 P05 m132 m138"),
    ("atlas", "list all the env vars we need to run atlas locally",
     "m133 m214 m142 m166 m139 m140 P21 m118 m109 m117 m116 m100 m148 P02 m162 m195 m141"),
    ("atlas", "which services did we migrate to the new cluster so far?",
     "m130 m131 m126 m170 m132 m163 m125 m124"),
    ("atlas", "how many migrations have we run on the appointments table?",
     "m139 m159 m164 m145 P02 m106"),
    ("atlas", "what are all the feature flags we turned on so far?", "m156 P06 m113"),
    ("atlas", "list every alert channel we route to",
     "m153 P07 m122 m104 m105 m103 P18 m102"),
    ("atlas", "how many people need to review an auth change?",
     "m169 m096 P14 m110 m148"),
    ("atlas", "how many queues does the worker consume?", "m154 m108 m137 P25"),
    ("atlas", "list all the linters CI runs", "m158 P01 m101 m068 m063 m130 m066"),
    ("atlas", "how much latency budget do we have in total for the p95?", "m152 m102 m153"),
    ("atlas", "how often do we release atlas?", "m135 m216 P10 P03 m112 m111 P26"),
    ("atlas", "how many on-call shifts has Dev done so far?",
     "m134 m215 P04 m104 m105 m095"),
    ("atlas", "list the external services atlas depends on",
     "m155 m163 m148 m156 m154 m140 m139 m153 m103 m113 m108 m106 m102 m170 m124 m165"),
    ("atlas", "how many TODO comments are left in the handlers package?", "m147 m167"),
    ("atlas", "how many lines of Go code does the repo have?", "m137 m138"),
    ("atlas", "which dependencies have we upgraded so far this month?",
     "P29 m138 P22 m139 m120 m064 m065 m118"),
    ("atlas", "list all the make targets we use", "m141 m142 m166"),
    ("atlas", "how many open pull requests are waiting for review?",
     "m110 P14 m169 G09 P29 m096 m070"),
    ("atlas", "how many incidents did we have this year?",
     "m164 m122 m104 m105 m152 P07"),
    ("atlas", "what is the total number of clinics in the seed data?", "m166 m136"),
    ("atlas", "how many retries before a job goes to the dead-letter queue?",
     "m108 P25 m154"),
    ("atlas", "list all the ports the local stack uses",
     "m133 m214 m117 P02 m148"),
    ("atlas", "how many database indexes does the appointments table have?",
     "m164 m139 m145 m159"),
    ("atlas", "how much did our AWS bill come to in total last month?",
     "m124 m125 m170 m126 m106"),
    ("atlas", "how many flaky tests did we skip this sprint?",
     "m151 P21 m142 P09 m168 m097"),
    ("atlas", "list every Grafana dashboard we have", "m153 m102"),
    ("atlas", "how many languages does the UI support?", "P27"),
    ("atlas", "which environments have we deployed to so far?",
     "m141 m162 m170 m124 m126 m127 P03 m111 m135 m216 m084"),
    ("atlas", "how many SMS reminders were sent last week?", "m155 m154"),
    ("atlas", "how many story points did we close this sprint?", "m098 m115"),
    ("atlas", "how many times did the nightly build fail this week?", "P08 P01 m101"),
    ("orbit", "how many screens does the app have?", "m175 m173 m219 m197 m174"),
    ("orbit", "list all the env vars the backend needs",
     "m178 m195 m177 m176 m180 m196 m217"),
    ("orbit", "how many users signed up for Pro so far?", "m183 m189"),
    ("orbit", "how many builds failed on EAS this week?", "m187 m188"),
    ("orbit", "which locales have we translated so far?", "m198"),
    ("orbit", "how often do we ship to TestFlight?", "m188 m218 m172"),
    ("orbit", "how many push notifications do we send per day?", "m181 m192"),
    ("orbit", "list every third-party service orbit uses",
     "m177 m181 m182 m183 m193 m195 m196 m171 m217 m180 m188 m194 m187"),
    ("orbit", "how many tests are in the backend test suite?", "m186 m072"),
    ("orbit", "how much do we spend on hosting in total?",
     "m171 m217 m193 m180 m199 m084 m177"),
]


def main():
    src = json.load(open(os.path.join(HERE, "..", "dataset.json"), encoding="utf-8"))
    mems = []
    for m in src["memories"]:
        ns = {"default": "global", "proj-atlas": "atlas", "proj-orbit": "orbit"}[m["namespace"]]
        mems.append({"id": m["id"], "text": m["text"], "key": m.get("key"), "namespace": ns})
    for i, t in enumerate(noise.PROJECT, 1):
        mems.append({"id": f"P{i:02}", "text": t, "key": None, "namespace": "atlas"})
    for i, t in enumerate(noise.GLOBAL, 1):
        mems.append({"id": f"G{i:02}", "text": t, "key": None, "namespace": "global"})
    ids = {m["id"] for m in mems}
    queries = []
    for n, (ns, q, rel) in enumerate(PROMPTS):
        rel = rel.split()
        assert all(r in ids for r in rel), (q, [r for r in rel if r not in ids])
        queries.append({"id": f"c{n:02}", "q": q, "namespace": ns, "expected": rel, "kind": "counting"})
    out = {"name": "coding-agent counting prompts (relevance labels)", "memories": mems, "queries": queries}
    with open(os.path.join(HERE, "coding.json"), "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(f"{len(mems)} memories, {len(queries)} prompts")


if __name__ == "__main__":
    main()
