#!/usr/bin/env bash
# Measures NFR-P1 to P6 and P9 on this machine and writes bench-out/report.md.
#
#   scripts/bench.sh            3 runs of 30 s per load test, about 7 minutes
#   scripts/bench.sh --quick    1 run of 5 s, to try the script
#
# The method is described in docs/perf-report.md. For figures that count, plug in the Mac and close
# other apps first.
set -euo pipefail
export LC_ALL=C # decimal points, whatever the system language
cd "$(dirname "$0")/.."

runs=3 seconds=30 warmup=5 kind="full run"
if [[ "${1:-}" == "--quick" ]]; then
  runs=1 seconds=5 warmup=1 kind="quick trial"
elif [[ $# -gt 0 ]]; then
  echo "usage: scripts/bench.sh [--quick]" >&2
  exit 2
fi
connections=100
encodings="Accept-Encoding: gzip, deflate, br, zstd" # what browsers send

for tool in cargo oha hyperfine jq curl; do
  command -v "$tool" >/dev/null || { echo "missing: $tool (brew install oha hyperfine jq)" >&2; exit 1; }
done

out=bench-out
port=${PORT:-3987}
base="http://127.0.0.1:$port"
app=target/release/rust_sorting_hat
mkdir -p "$out"
rm -f "$out"/*.json "$out"/*.md "$out"/*.txt

if curl --silent --max-time 2 "$base/healthz" >/dev/null; then
  echo "port $port is in use, choose another with PORT=…" >&2
  exit 1
fi

server=""
stop_server() {
  if [[ -n "$server" ]]; then
    kill "$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
    server=""
  fi
}
trap stop_server EXIT

# Default settings, as a visitor would meet them: every request is logged (to nowhere) and compressed.
start_server() {
  HOST=127.0.0.1 PORT=$port "$app" >/dev/null &
  server=$!
  curl --silent --fail --output /dev/null --retry 50 --retry-delay 1 --retry-connrefused "$base/healthz"
}

rss_mib() { ps -o rss= -p "$server" | awk '{ printf "%.1f", $1 / 1024 }'; }

# The median of the numbers on stdin.
median() { sort -n | awk '{ v[NR] = $1 } END { print (NR % 2) ? v[(NR + 1) / 2] : (v[NR / 2] + v[NR / 2 + 1]) / 2 }'; }

# load_test <name> <oha arguments…>: a warm-up, then the runs. Any answer but 200 stops the script.
load_test() {
  local name=$1 run file
  shift
  echo "── $name: $runs × $seconds s, $connections connections"
  oha --no-tui -c $connections -z "${warmup}s" -H "$encodings" "$@" >/dev/null
  for ((run = 1; run <= runs; run++)); do
    file="$out/$name-$run.json"
    oha --no-tui --output-format json -w -c $connections -z "${seconds}s" -H "$encodings" "$@" >"$file"
    jq -e '(.errorDistribution == {}) and (.statusCodeDistribution | keys == ["200"])' "$file" >/dev/null ||
      { echo "$name: not every answer was a 200" >&2; exit 1; }
  done
}

# load <name> <jq path> <factor>: the median over the runs. No name may start with another one and a dash.
load() { jq "$2 * $3" "$out/$1"-*.json | median; }

echo "── build"
cargo build --release --locked --bins
commit=$(git rev-parse --short HEAD)
[[ -z "$(git status --porcelain --untracked-files=no)" ]] || commit="$commit plus uncommitted changes"

echo "── scoring (criterion)"
cargo bench --locked --bench scoring -- --noplot >"$out/criterion.txt" 2>&1
nanoseconds() { jq '.median.point_estimate' "target/criterion/decode_and_score/$1/new/estimates.json"; }

echo "── calibrator and cold start (hyperfine)"
hyperfine --style none --warmup 1 --runs 10 --export-json "$out/calibrate.json" \
  "target/release/calibrate --samples 1000000" >/dev/null
# From starting the process until /healthz has answered. `kill -9` leaves the graceful stop out.
cat >"$out/cold-start.sh" <<SCRIPT
HOST=127.0.0.1 PORT=$port $app >/dev/null & server=\$!
until HOST=127.0.0.1 PORT=$port $app --healthcheck 2>/dev/null; do :; done
kill -9 \$server
SCRIPT
hyperfine --style none --warmup 3 --runs 30 --export-json "$out/cold-start.json" \
  "bash $out/cold-start.sh" >/dev/null 2>&1

load_before=$(uptime | sed 's/.*averages*: *//')
start_server
sleep 1
idle=$(rss_mib)

code=$(jq -r '.[] | select(.name == "SERPENT") | .code' conformance/fixtures/results.json)
long_code=$(jq -r '.[] | select(.name == "X_SERPENT") | .code' conformance/fixtures/results.json)

# The memory is sampled twice a second during the test that NFR-P5 names.
(while sleep 0.5; do rss_mib; echo; done) >"$out/rss.txt" 2>/dev/null &
sampler=$!
load_test result "$base/r/$code"
kill "$sampler" 2>/dev/null || true
wait "$sampler" 2>/dev/null || true
peak=$(sort -n "$out/rss.txt" | tail -1)

load_test answer -m POST -H "HX-Request: true" -T application/x-www-form-urlencoded \
  -d "m=s&a=34152341523415234152&v=4" "$base/quiz/answer"
load_test extended-result "$base/r/$long_code"
load_test landing "$base/"
stop_server

verdict() { awk -v value="$1" -v sign="$2" -v limit="$3" \
  'BEGIN { print ((sign == ">=") ? value >= limit : value <= limit) ? "pass" : "**fail**" }'; }
round() { awk -v value="$1" -v digits="$2" 'BEGIN { printf "%." digits "f", value }'; }

standard=$(nanoseconds standard)
extended=$(nanoseconds extended)
size=$(wc -c <"$app" | awk '{ printf "%.1f", $1 / 1000000 }')
# hyperfine 2 lists `measurements`, hyperfine 1 a plain list of `times`. Both are in seconds.
milliseconds() { jq '.results[0] | .times // [.measurements[].time_wall_clock.value] | .[] * 1000' "$1" | median; }
calibrate=$(milliseconds "$out/calibrate.json")
cold=$(milliseconds "$out/cold-start.json")
rps=$(load result .summary.requestsPerSec 1)
p99=$(load result .latencyPercentiles.p99 1000)
answer_p99=$(load answer .latencyPercentiles.p99 1000)

machine=$(uname -sm)
processor=$(sysctl -n machdep.cpu.brand_string 2>/dev/null || awk -F': ' '/model name/ { print $2; exit }' /proc/cpuinfo)
system=$(sw_vers 2>/dev/null | awk -F':[ \t]*' '/ProductName|ProductVersion/ { printf "%s ", $2 }' || true)
power=$(pmset -g batt 2>/dev/null | head -1 | sed "s/Now drawing from //; s/'//g" || true)

{
  echo "| Setting | Value |"
  echo "|---|---|"
  echo "| Date | $(date '+%Y-%m-%d %H:%M'), $kind |"
  echo "| Commit | $commit |"
  echo "| Machine | $processor, $(getconf _NPROCESSORS_ONLN) cores, $machine ${system% } |"
  echo "| Power | ${power:-unknown} |"
  echo "| Load average before the load tests | ${load_before:-} |"
  echo "| Tools | $(rustc --version | cut -d' ' -f1,2), $(oha --version), $(hyperfine --version) |"
  echo "| Load | $connections connections with keep-alive, $warmup s warm-up, then $runs × $seconds s; medians of the runs |"
  echo
  echo "| Requirement | Measured | Limit | Result |"
  echo "|---|---|---|---|"
  echo "| NFR-P1 decode, score and explain, median | $(round "$standard" 0) ns Standard, $(round "$extended" 0) ns Extended | 5000 ns | $(verdict "$extended" '<=' 5000) |"
  echo "| NFR-P2 \`GET /r/{code}\`, throughput | $(round "$rps" 0) req/s | ≥ 20000 req/s | $(verdict "$rps" '>=' 20000) |"
  echo "| NFR-P2 \`GET /r/{code}\`, p99 | $(round "$p99" 2) ms | 5 ms | $(verdict "$p99" '<=' 5) |"
  echo "| NFR-P3 \`POST /quiz/answer\`, p99 | $(round "$answer_p99" 2) ms | 3 ms | $(verdict "$answer_p99" '<=' 3) |"
  echo "| NFR-P4 binary with all assets | $size MB | 15 MB | $(verdict "$size" '<=' 15) |"
  echo "| NFR-P5 memory, idle | $idle MiB | 25 MB | $(verdict "$idle" '<=' 23.8) |"
  echo "| NFR-P5 memory, highest under the NFR-P2 load | $peak MiB | 60 MB | $(verdict "$peak" '<=' 57.2) |"
  echo "| NFR-P6 cold start to first response, median | $(round "$cold" 1) ms | 50 ms | $(verdict "$cold" '<=' 50) |"
  echo "| NFR-P9 calibrator, 1M samples, median | $(round "$calibrate" 0) ms | 1000 ms | $(verdict "$calibrate" '<=' 1000) |"
  echo
  echo "| Load test | Requests/s | p50 | p95 | p99 | Body |"
  echo "|---|---|---|---|---|---|"
  for name in result extended-result answer landing; do
    echo "| \`$name\` | $(round "$(load $name .summary.requestsPerSec 1)" 0)" \
      "| $(round "$(load $name .latencyPercentiles.p50 1000)" 2) ms" \
      "| $(round "$(load $name .latencyPercentiles.p95 1000)" 2) ms" \
      "| $(round "$(load $name .latencyPercentiles.p99 1000)" 2) ms" \
      "| $(round "$(load $name .summary.sizePerRequest 0.001)" 1) KB |"
  done
} >"$out/report.md"

echo
cat "$out/report.md"
