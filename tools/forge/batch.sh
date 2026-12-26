# sh batch.sh OUT ids or packs...   the blind player twice, then the lines that tell what each thing is
out=$1; shift
python titles.py > /dev/null
python export.py "$@" > "$out.0" && python blind.py 1 "$@" > "$out.1" && python export.py "$@" >> "$out.0" && python blind.py 2 "$@" > "$out.2" && python export.py "$@" >> "$out.0" && python tell.py "$@" > "$out.3" && python export.py "$@" >> "$out.0"
echo batch over
