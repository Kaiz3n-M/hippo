"""soup.py OUT MODEL MODEL...: the mean of several models' weights."""
import sys, shutil, pathlib
from safetensors.torch import load_file, save_file
out, *ms = sys.argv[1:]
sd = [load_file(f"{m}/model.safetensors") for m in ms]
pathlib.Path(out).mkdir(parents=True, exist_ok=True)
for f in ("config.json", "tokenizer.json"): shutil.copy(f"{ms[0]}/{f}", f"{out}/{f}")
save_file({k: sum(s[k].float() for s in sd) / len(sd) if v.is_floating_point() else v for k, v in sd[0].items()}, f"{out}/model.safetensors", metadata={"format": "pt"})
