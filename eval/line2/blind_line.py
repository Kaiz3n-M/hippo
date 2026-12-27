"""eval/line/blind.py under a name of its own."""
import os
_p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "line", "blind.py"); __file__ = _p
exec(compile(open(_p).read(), _p, "exec"))
