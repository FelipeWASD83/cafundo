#!/bin/sh
# Tests of the game, each in its own process at the same time.
cd "$(dirname "$0")/.."
cargo test -p cafundo --no-run --message-format short 2>&1 | grep -E "error|warning"
out="$TEMP/cafundo-tests"; mkdir -p "$out"
newest() { ls -t target/debug/build/cafundo/*/out/$1-*.exe | head -1; }
i=$PWD/$(newest interface); s=$PWD/$(newest sound)
cd crates/game
for t in a_whole every_letter controller every_text everything slow_mouse; do nice -n 19 timeout 500 "$i" $t --nocapture > "$out/$t" 2>&1 & done
nice -n 19 timeout 500 "$s" > "$out/sound" 2>&1 &
wait
for t in a_whole every_letter controller every_text everything slow_mouse sound; do echo "== $t: $(grep "test result" "$out/$t")"; grep -v "^test \|^running\|^$\|BACKTRACE\|^failures\|test result\|^    [a-z_]*$" "$out/$t" | cut -c1-230 | head -${1:-45}; done
