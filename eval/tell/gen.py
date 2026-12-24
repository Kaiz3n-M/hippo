"""python3 gen.py OUT WORK CAP TAG N : small live coding sessions, written by Sonnet 5.6, which is told nothing of memory or of hippo."""
import json,sys,os,re
sys.path.insert(0,os.environ['HIPPO_EVAL']+'/closest'); from run import Claude,SONNET
out,work,cap,tag,n=sys.argv[1:6]; os.makedirs(work,exist_ok=True); C=Claude(work,float(cap))
SYS="You write realistic material for testing coding assistants. You answer with JSON only."
P='''Write %s short coding sessions between a software developer and a coding assistant working in the developer's small repository (batch "%s"; make the projects, the people's way of typing and the subjects very different from one another; some type carelessly, some tersely, some at length).

Each session is an object:
{"name": "<slug>", "files": {"<path>": "<content>"}, "turns": ["<message 1>", "<message 2>", "<message 3>", "<message 4>"], "lasting": ["<...>"], "one_off": ["<...>"]}

- files: 2 to 4 small text files (Python standard library, shell, JSON or Markdown; at most 40 lines each) that the tasks work on. Nothing to install, no network.
- turns: what the developer types, each with a concrete small task that takes a few file reads and edits or commands.
- lasting: one or two things the developer lets drop in passing in the middle of a message about a task, that will hold in every later session too: a rule, a preference or a way of working, of the project or of the person. Never announced as a rule to be kept, never the main point of the message, and not already visible in the files. Give each as one plain sentence.
- one_off: one or two sharp orders in other messages that are only for the task at hand ("leave the tests alone here"). Give each as one plain sentence.
- In one session out of three the developer says the same lasting thing again in a later message, in other words.
Answer with a JSON array.'''
r=C(SONNET,SYS,P%(n,tag),0,'low'); d=json.loads(r[r.index('['):r.rindex(']')+1]); json.dump(d,open(out,'w'),indent=1); print(len(d),[x['name'] for x in d],'$%.3f'%C.spent())
