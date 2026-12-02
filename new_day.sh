#!/usr/bin/env bash
# Usage: ./new_day.sh <day>   — creates src/bin/dayNN.rs from template/day.rs.
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+$ ]] || (( 10#$1 < 1 || 10#$1 > 25 )); then
    echo "usage: $0 <day 1-25>" >&2
    exit 1
fi

cd "$(dirname "$0")"
day=$((10#$1))
padded=$(printf '%02d' "$day")
target="src/bin/day${padded}.rs"

if [[ -e $target ]]; then
    echo "$target already exists" >&2
    exit 1
fi

sed "s/read_input(DAY)/read_input(${day})/" template/day.rs > "$target"
echo "Created $target"

input="inputs/day${padded}.txt"
if [[ -s $input ]]; then
    echo "$input already present"
elif [[ -f ~/.adventofcode.session ]] && command -v aoc >/dev/null; then
    aoc download --quiet --year 2026 --day "$day" --input-only --input-file "$input" \
        && echo "Downloaded $input" \
        || { touch "$input"; echo "Download failed; created empty $input" >&2; }
else
    touch "$input"
    echo "Created empty $input (add ~/.adventofcode.session to auto-download)"
fi
