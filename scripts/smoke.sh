#!/bin/bash
# Exercise the installed textchart: every form, every flag, every path.
# The binary under test is the one on PATH — the installed one.
BIN="${BIN:-$(command -v textchart)}"
REPO="${REPO:-$HOME/.x-repo/github.com/textchart/textchart}"
DEMOS="$REPO/demos"
OUT="$DEMOS/out"
pass=0; fail=0
ok()   { pass=$((pass+1)); }
bad()  { fail=$((fail+1)); printf '  FAIL %s\n' "$1"; }
check(){ # name, expected-substring, output
  if printf '%s' "$3" | grep -qF -- "$2"; then ok; else bad "$1 (missing: $2)"; printf '%s\n' "$3" | head -3 | sed 's/^/      /'; fi
}

echo "binary: $BIN"

# --- 1. every demo document, every variant, byte for byte against the snapshot
echo "== 1. apply over every demo =="
mismatch=0; n=0
for doc in "$DEMOS"/*.json; do
  name=$(basename "$doc" .json)
  for variant in plain mini emoji cell; do
    case $variant in
      plain) args=() ;;
      mini)  args=(--mini) ;;
      emoji) args=(--mode emoji) ;;
      cell)  args=(--mode emoji --cell) ;;
    esac
    snap="$OUT/$name.txt"
    [ "$variant" = mini ] && snap="$OUT/$name.mini.txt"
    [ "$variant" = emoji ] && snap="$OUT/$name.emoji.txt"
    [ "$variant" = cell ] && snap="$OUT/$name.cell.txt"
    [ -f "$snap" ] || continue
    n=$((n+1))
    got=$("$BIN" apply "$doc" ${args[@]+"${args[@]}"} 2>/dev/null)
    want=$(cat "$snap")
    if [ "$got" != "$want" ]; then
      mismatch=$((mismatch+1)); bad "apply $name ($variant)"
    else ok; fi
  done
done
echo "  $n snapshots compared, $mismatch mismatched"

# --- 2. the line variant: a document forced into another shape
echo "== 2. apply --type =="
for f in "$OUT"/*.line.txt; do
  name=$(basename "$f" .line.txt)
  doc="$DEMOS/$name.json"
  [ -f "$doc" ] || continue
  got=$("$BIN" apply "$doc" --type line 2>/dev/null)
  want=$(cat "$f")
  if [ "$got" = "$want" ]; then ok; else bad "apply --type line $name"; fi
done

# --- 3. every form, from flags
echo "== 3. every form from flags =="
run_form() {
  local name="$1"; shift
  local out err code
  out=$("$BIN" "$@" 2>/tmp/tc-err); code=$?; err=$(cat /tmp/tc-err)
  if [ $code -ne 0 ]; then bad "$name (exit $code): $err"; return; fi
  if [ -z "$out" ]; then bad "$name (no output)"; return; fi
  ok
}
run_form bar          bar --item dev=10192 --item test=12841
run_form stacked      stacked --item dev=10192 --item test=12841
run_form sparkline    sparkline --series "join=4.1,4.6,5.0,4.2"
run_form line         line --series "join=4.1,4.6,5.0,4.2" --label a --label b --label c --label d
run_form dot          dot --point 1,12 --point 2,30
run_form heatmap      heatmap --row "12-17=0,1,2" --row "18-24=3,2,1" --levels 4
run_form pictogram    pictogram --item "周一=34" --item "周二=41" --unit 10
run_form matrix       matrix --col linux --col darwin --row "统计=ok,ok" --row "表格=ok,warn"
run_form gantt        gantt --task "设计=0,1" --scale W1 --scale W2
run_form bullet       bullet --item "测试=12841,10192"
run_form diverging    diverging --item "tls=-84" --item "udp=12"
run_form funnel       funnel --item "访问=10000" --item "注册=2000"
run_form boxplot      boxplot --row "/api=12,34,58,91,210"
run_form quadrant     quadrant --item "热力网格=0.18,0.82,90" --group 值得做

# --- 4. the flags path and the document path agree
echo "== 4. flags and document agree =="
cat > /tmp/tc-same.json <<'JSON'
{ "spec": "textchart/v1", "type": "bar",
  "data": [{ "label": "dev", "value": 10192 }, { "label": "test", "value": 12841 }] }
JSON
a=$("$BIN" bar --item dev=10192 --item test=12841)
b=$("$BIN" apply /tmp/tc-same.json)
if [ "$a" = "$b" ]; then ok; else bad "bar flags vs document"; printf '%s\n---\n%s\n' "$a" "$b"; fi

# --- 5. the common flags
echo "== 5. common flags =="
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --mode emoji); check "emoji mode" "🟦" "$out"
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --mode emoji --cell); check "cell" "🟦" "$out"
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --mini);        check "mini" "█" "$out"
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --with-source); check "with-source" "data: " "$out"
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --no-legend);   check "no-legend" "" "$out"
if "$BIN" apply "$DEMOS/gonet-code-stats.json" --no-legend | grep -q legend; then bad "no-legend still prints a legend"; else ok; fi
out=$("$BIN" line --series "a=1,2,3" --title "我的标题"); check "title" "我的标题" "$out"
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --width 40);    ok
out=$("$BIN" apply "$DEMOS/gonet-code-stats.json" --height 5);    ok
out=$("$BIN" bar --item a=1 --item b=2 --max 10);                 ok
out=$("$BIN" bar --item a=1 --item b=2 --no-legend);              ok

# --- 6. stdin
echo "== 6. stdin =="
out=$(cat "$DEMOS/gonet-code-stats.json" | "$BIN" apply -); check "apply -" "10,192" "$out"

# --- 7. the rest of the commands
echo "== 7. validate / kinds / help =="
out=$("$BIN" validate "$DEMOS/gonet-code-stats.json"); check "validate ok" "is a valid" "$out"
out=$("$BIN" validate "$DEMOS/nope.json" 2>&1); if [ $? -ne 0 ]; then ok; else bad "validate of a missing file should fail"; fi
out=$("$BIN" kinds); check "kinds" "quadrant" "$out"
out=$("$BIN" --help); check "help" "textchart apply" "$out"
out=$("$BIN" bar --help); check "bar help" "--item" "$out"
out=$("$BIN" heatmap --help); check "heatmap help" "--row" "$out"

# --- 8. the refusals
echo "== 8. refusals =="
refuse() { # name, args...
  local name="$1"; shift
  if "$BIN" "$@" >/dev/null 2>&1; then bad "$name should have been refused"; else ok; fi
}
refuse "render is gone"      render "$DEMOS/gonet-code-stats.json"
refuse "a file to a form"    bar "$DEMOS/gonet-code-stats.json"
refuse "unknown flag"        bar --nope 1
refuse "not a number"        bar --item a=many
refuse "unknown type"        apply /dev/null
refuse "unknown command"     nosuchcommand

echo
echo "passed $pass, failed $fail"
[ "$fail" -eq 0 ]
