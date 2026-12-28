#!/bin/bash
# Run scmt over many libraries (never the held-out ones); report crashes and slow runs. usage: crash.sh OUT DIR...
ulimit -c 0; ulimit -v 3000000 # a runaway run must never take the PC down
o=$1; shift; : > "$o"; export C=$(dirname "$0")/../target/release/scmt
printf '%s\n' "$@" | grep -vE 'fancy-regex|/elf-0|kamadak|jinja2|requests|/markdown/' | xargs -P 2 -I{} bash -c 's=$(date +%s%N); timeout 60 $C dump --root "{}" >/dev/null 2>&1; r=$?; t=$(( ($(date +%s%N)-s)/1000000 )); [ $r != 0 ] && echo "exit $r {}"; [ $t -gt 4000 ] && echo "slow ${t}ms {}"; true' >> "$o" 2>/dev/null; echo done >> "$o"
