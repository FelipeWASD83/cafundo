#!/bin/sh
# Photos of the screens named, in two processes, joined in one sheet: tools/shots.sh OUT WIDTH HEIGHT EACH moment...
out=$1; w=$2; h=$3; each=$4; shift 4
mkdir -p "$out"
n=$#; half=$(( (n + 1) / 2 )); a=""; b=""; files=""; k=0
for m in "$@"; do k=$((k+1)); [ $k -le $half ] && a="$a $m" || b="$b $m"; files="$files $out/$m.png"; done
target/debug/photos.exe "$out" $w $h $a > "$out/a.log" 2>&1 & 
[ -n "$b" ] && target/debug/photos.exe "$out" $w $h $b > "$out/b.log" 2>&1
wait
grep -h -A3 "panicked" "$out"/a.log "$out"/b.log
python tools/art/sheet.py "$out/folha.jpg" $each 2 $files
