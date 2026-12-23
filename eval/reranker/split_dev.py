"""Development questions only: the even half of eval/dataset.json (every
memory stays), dev_dataset.json and fresh/dev.json. usage: split_dev.py REPO OUT"""
import json, sys
repo, out = sys.argv[1:]
d = json.load(open(f"{repo}/eval/dataset.json")); d["queries"] = d["queries"][0::2]
json.dump(d, open(f"{out}/dataset_even.json", "w"))
for a, b in [("dev_dataset", "dev_dataset"), ("fresh/dev", "fresh_dev")]:
    json.dump(json.load(open(f"{repo}/eval/{a}.json")), open(f"{out}/{b}.json", "w"))
