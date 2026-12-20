#!/usr/bin/env bash
# Fail when a measured number is over its budget (docs/PERFORMANCE.md "Budgets", M61-011).
#
#   scripts/budget.sh size      stripped desktop binary and the web bundle, from the built artifacts
#   scripts/budget.sh probes    typing and Garden-carry probes (headless frames, release, a few minutes)
#   scripts/budget.sh perf [n]  scripts/perf.sh: start, memory, CPU, wake-ups (needs sway and a GPU; n runs, default 5)
#   scripts/budget.sh all       the three above (size last: perf builds the shipped binary)
#
# Budgets are the value measured when the budget was set plus a margin for noise, so a pass means
# "not worse than the recorded win", not "as good as the best run". A budget moves only in a task
# that records the new measurement in PERFORMANCE.md; never raise one to make a change pass.
# `size` is the one mode check.sh runs: it is deterministic, and skips an artifact that is not built.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
fail=0

# check <label> <value> <budget> <unit>: ok when value <= budget.
check() {
    if awk -v v="$2" -v b="$3" 'BEGIN { exit !(v + 0 <= b + 0) }'; then
        printf 'ok    %-44s %10s %-4s (budget %s)\n' "$1" "$2" "$4" "$3"
    else
        printf 'OVER  %-44s %10s %-4s (budget %s)\n' "$1" "$2" "$4" "$3"
        fail=1
    fi
}

mb() { awk -v b="$1" 'BEGIN { printf "%.2f", b / 1000000 }'; }

size() {
    local bin=target/release/app-ui wasm=target/web/pkg/ksic_bg.wasm tmp
    if [ -f "$bin" ]; then
        tmp="$(mktemp)"
        strip -o "$tmp" "$bin"
        check "desktop binary, stripped" "$(mb "$(stat -c %s "$tmp")")" 58.5 MB
        rm -f "$tmp"
    else
        echo "skip  desktop binary: $bin is not built (cargo build --release -p app-ui)"
    fi
    if [ -f "$wasm" ]; then
        check "web wasm, raw" "$(mb "$(stat -c %s "$wasm")")" "${WASM_RAW_BUDGET:-26.0}" MB
        if command -v brotli >/dev/null; then
            check "web wasm, brotli -q 11" "$(mb "$(brotli -q 11 -c "$wasm" | wc -c)")" "${WASM_BR_BUDGET:-7.6}" MB
        fi
        check "web js, raw" "$(awk -v b="$(stat -c %s "$(dirname "$wasm")/ksic.js")" 'BEGIN { printf "%.0f", b / 1000 }')" 190 KB
    else
        echo "skip  web bundle: $wasm is not built (scripts/build-web.sh --release)"
    fi
}

# Debug-format durations ("4.8ms", "812.3µs", "1.2s") to milliseconds.
to_ms() {
    awk '{ v = $1; if (v ~ /µs$/) { sub(/µs$/, "", v); v /= 1000 } else if (v ~ /ms$/) sub(/ms$/, "", v); else if (v ~ /s$/) { sub(/s$/, "", v); v *= 1000 } printf "%.2f", v }'
}

probes() {
    local out
    # Release without LTO and with 16 codegen units, as in PERFORMANCE.md Run 28: the same probe
    # code as the shipped build, minus the link time. Numbers are medians inside one process.
    # Set per command, not exported: perf.sh builds the shipped (fat LTO) binary in the same run.
    local lite=(env CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 MALLOC_ARENA_MAX=1)
    out="$("${lite[@]}" KSIC_BENCH_SIZES=20000,200000 cargo test --release -q -p app-ui --lib typing_frame_cost -- --ignored --nocapture --test-threads=1 2>&1)" || { echo "$out" | tail -20; exit 1; }
    for size in 20000 200000; do
        v="$(echo "$out" | awk -v s="$size" '$1 == s && /keystroke/ { print $NF }' | to_ms)"
        [ -n "$v" ] || { echo "budget.sh: no keystroke line for $size B" >&2; exit 1; }
        check "keystroke in a $((size / 1000)) KB note (edit + frame)" "$v" "$(if [ "$size" = 20000 ]; then echo 1.8; else echo 8.0; fi)" ms
    done
    out="$("${lite[@]}" KSIC_BENCH_NOTES=5000 KSIC_BENCH_FOLDERS=100 cargo test --release -q -p app-ui --lib garden_scale_cost -- --ignored --nocapture --test-threads=1 2>&1)" || { echo "$out" | tail -20; exit 1; }
    v="$(echo "$out" | awk '/^carry step \+ frame:/ { v = $6; sub(/,$/, "", v); print v }' | to_ms)"
    [ -n "$v" ] || { echo "budget.sh: no Garden carry line" >&2; exit 1; }
    check "Garden: carry one cell + frame, 5,000 notes" "$v" 4.0 ms
}

perf() {
    local out
    out="$(scripts/perf.sh "${1:-5}")"
    echo "$out" | sed -n '/^| Metric/,/^| Stripped/p'
    row() { echo "$out" | awk -F'|' -v k="$1" '$2 ~ k { gsub(/ /, "", $3); sub(/[A-Za-z\/]+$/, "", $3); print $3; exit }'; }
    check "launch to first frame" "$(row 'Launch')" 45 ms
    check "idle RssAnon" "$(row 'RssAnon')" 10.0 MB
    check "CPU, first 6 s" "$(row 'CPU')" 65 ms
    check "idle wake-ups" "$(row 'wake')" 7 "/s"
}

mode="${1:-size}"
case "$mode" in
    size) size ;;
    probes) probes ;;
    perf) perf "${2:-5}" ;;
    all) probes; perf "${2:-5}"; size ;;  # perf.sh builds the shipped binary that size measures
    *) echo "usage: budget.sh size|probes|perf [runs]|all" >&2; exit 2 ;;
esac
[ "$fail" = 0 ] || { echo "budget.sh: a budget is over; see PERFORMANCE.md Budgets" >&2; exit 1; }
