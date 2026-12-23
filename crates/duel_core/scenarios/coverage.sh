#!/usr/bin/env bash
# What the rule scenarios reach of the engine (docs/plans/done/rules-spec.md): engine code no scenario runs is behavior
# that no written rule describes yet. Plays the scenarios alone (not the other tests), then prints the coverage of each
# file of crates/duel_core/src/game/ and writes an HTML report of the lines no scenario reached.
#
# --check: also fails if the total is below the floor (`coverage_floor`, next to this script), or if the floor went
# down from the one already pushed (the floor only goes up). Run by packaging/ci-local.sh.
#
# Needs cargo-llvm-cov and the llvm-tools component (both in the dev shell; else
# `rustup component add llvm-tools-preview && cargo install cargo-llvm-cov --locked`).
# Usage: crates/duel_core/scenarios/coverage.sh [--check]   (report in target/rules-coverage/html/index.html)
set -euo pipefail
cd "$(dirname "$0")/../../.."
floor_file=crates/duel_core/scenarios/coverage_floor

# Only the fight's rules (game/): not the bots' lookahead (imagine.rs), versus fights (a dev tool), nor the English
# log and the prompt phrases (report/text.rs, report/ask.rs), which say what happened but decide nothing; not the
# scenario player itself, the helpers that hold no rule (used.rs, util.rs, test_support.rs), nor the standard library.
ignore='duel_core/src/(bot|card|content|describe|lang|run|scenario|tests)/|duel_core/src/(lib|rng|setup|record|used|util|test_support)\.rs|game/state/imagine\.rs|game/enemy/versus\.rs|game/report/(text|ask)\.rs|/rustlib/'
out=target/rules-coverage

cargo llvm-cov clean -p duel_core
cargo llvm-cov -p duel_core --lib --no-report -- tests::scenarios
cargo llvm-cov report -p duel_core --html --output-dir "$out" --ignore-filename-regex "$ignore"
echo
echo "Lines of the engine run by the rule scenarios (columns: file, lines, missed, covered):"
summary=$(cargo llvm-cov report -p duel_core --summary-only --ignore-filename-regex "$ignore")
echo "$summary" |
    awk '$1 ~ /\.rs$/ { f = $1; sub(/.*\/src\/game\//, "", f); printf "  %-28s %5s %5s %8s\n", f, $8, $9, $10; l += $8; m += $9 }
         END { if (l) printf "  %-28s %5d %5d %7.1f%%\n", "total", l, m, 100 * (l - m) / l }'
total=$(echo "$summary" | awk '$1 ~ /\.rs$/ { l += $8; m += $9 } END { if (l) printf "%.1f", 100 * (l - m) / l }')
echo
echo "Lines no scenario reaches, in red: $out/html/index.html"

[ "${1:-}" = "--check" ] || exit 0
floor=$(tr -d '[:space:]' < "$floor_file")
below() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a < b) }'; }
if below "$total" "$floor"; then
    echo "coverage: ${total}% is below the floor (${floor}%, $floor_file): a new rule of the engine needs its scenario" >&2
    exit 1
fi
# The floor only goes up: never below the one already pushed.
if pushed=$(git show "@{upstream}:$floor_file" 2> /dev/null) && below "$floor" "$(echo "$pushed" | tr -d '[:space:]')"; then
    echo "coverage: the floor went down ($floor_file: ${pushed}% pushed, ${floor}% now); it only goes up" >&2
    exit 1
fi
echo "coverage: ${total}%, floor ${floor}%"
if below "$floor" "$total"; then
    echo "coverage: above the floor; raise it with: echo $total > $floor_file" >&2
fi
