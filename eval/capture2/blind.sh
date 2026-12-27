#!/bin/sh
# The blind run, after rule and program are committed. Every step goes on where it was cut off; answers and notes are not printed.
set -e
P=quillhaven,brackwell,ostrander; A=hooks,agent,both,mem0,capture
python3 gen.py write quillhaven brackwell ostrander
python3 gen.py check quillhaven brackwell ostrander
python3 gen.py freeze quillhaven brackwell ostrander
for p in quillhaven brackwell ostrander; do "$MEM0_PY" reference_arm.py save $p; done
for a in hooks agent both capture; do python3 run.py save $a $P; done
python3 run.py ask $A $P
python3 run.py cover $A $P
python3 run.py noise $A $P
for p in quillhaven brackwell ostrander; do python3 run.py judge $A $p; done
python3 verdict.py $P
