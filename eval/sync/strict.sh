#!/bin/sh
# The hippo of machine c in a quarter of the runs: the source of a commit with
# one more secret rule, for the word zqgrove. COMMIT is the frozen one, by its
# hash. usage: strict.sh REPOSITORY COMMIT COPY (a new folder)
set -eu
repo=$1 commit=$2 copy=$3
case $commit in *[!0-9a-f]*|"") echo "name the commit by its hash" >&2; exit 1 ;; esac
mkdir "$copy"
git -C "$repo" archive "$commit" > "$copy.tar"
tar -x -C "$copy" -f "$copy.tar"
f=$copy/src/secrets.rs
perl -0pi -e 's/(            mk\("hippo sync key",)/            mk("a word", "zqgrove", 0, None),\n$1/; s/(        "hippo sync key" => )/        "a word" => &["zqgrove"],\n$1/' "$f"
test "$(grep -c zqgrove "$f")" = 2
