"""eval/ask2/study.py with two arms: --store NAME=WITHOUT_FLOOR.json,WITH_FLOOR.json. In the report "ask" is the build with it."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study  # noqa: E402


class Two(list):
    def __getitem__(self, i):
        return super().__getitem__(i) if i < len(self) else None


study.ARMS = Two(["no floor", "ask"])
if __name__ == "__main__":
    study.main()
