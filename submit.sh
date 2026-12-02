#!/usr/bin/env bash
# Usage: ./submit.sh <day> <part>   — runs dayNN and submits that part's answer via aoc-cli.
set -euo pipefail

if [[ $# -ne 2 || ! $1 =~ ^[0-9]+$ || ! $2 =~ ^[12]$ ]]; then
    echo "usage: $0 <day> <part 1|2>" >&2
    exit 1
fi

cd "$(dirname "$0")"
day=$((10#$1))
part=$2
padded=$(printf '%02d' "$day")

output=$(cargo run --quiet --release --bin "day${padded}")
echo "$output"
answer=$(sed -n "s/^Part ${part}: //p" <<<"$output")

if [[ -z $answer || $answer == 0 ]]; then
    echo "No answer for part $part (got '${answer}'); not submitting." >&2
    exit 1
fi

echo "Submitting day $day part $part: $answer"
aoc submit --year 2026 --day "$day" "$part" "$answer"
