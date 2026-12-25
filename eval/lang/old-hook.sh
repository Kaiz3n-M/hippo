#!/bin/sh
# Build B of round two: no language has a cut of its own, so the prompt hook reads every prompt as it does an English one. Run in the repository
# before `cargo build --release`; `git checkout src/lang.rs` afterwards.
sed -i.bak -E '/let at_60/,/};/s/Some\(0\.[0-9]+\)/None/' src/lang.rs && rm src/lang.rs.bak
