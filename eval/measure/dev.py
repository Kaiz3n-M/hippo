"""Stage B's material: python3 dev.py write|check|draw KEEP [WORK [MODELS HIPPO OUT]]. As eval/rewrite/dev.py, with other repositories and four jobs whose changes hold at once."""
import os, runpy, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.join(HERE, "..", d) for d in ("rewrite", "line", "books", "closest", "agentic")]
import blind as X
p = os.path.join(HERE, "..", "rewrite", "dev.py"); s = open(p).read()
def r(a, b):
    global s; assert s.count(a) == 1, a; s = s.replace(a, b)
r('REPOS = [("roastery", X.PY, "order handling and roasting plans of a small coffee roastery"), ("lockers", X.JS, "a back end for parcel lockers in apartment houses"), ("fieldtrip", X.PY, "bookings and consent forms for school trips")]',
  'REPOS = [("choir", X.PY, "rehearsals, attendance and concert tickets of a town choir"), ("sharedcars", X.JS, "a back end for a village car-sharing club"), ("vetclinic", X.PY, "appointments, reminders and medicine stock of a small veterinary clinic"), ("compost", X.JS, "collection rounds and sensor readings of a municipal composting site")]')
r("The jobs: 3 requests", "The jobs: 4 requests"); r("in which 4 to 6 of the noted values end up different", "in which 3 to 5 of the noted values end up different")
r("The jobs are independent and touch different notes.", "Every change holds from now on: no start date, no transition, nothing planned for later. The jobs are independent and touch different notes.")
exec(compile(s.replace("os.path.abspath(__file__)", repr(p)), p, "exec"))
