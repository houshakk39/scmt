# Round 10: answer keys of the four large projects, one after the other. usage: systemd-run --user --scope -p MemoryMax=6G bash bench/keys10.sh [PROJECT...]
cd "$(dirname "$0")"; . ./envb.sh; export SKIP_COMMENTS=1
WANT=" $* "
k(){ [ "$WANT" = "  " ] || [[ "$WANT" == *" $1 "* ]] || return 0; echo "== $1 $(date +%T)"; timeout 5400 python3 -I truth.py work/r10/$1 work/r10-$1.json "$2" || echo "FAILED $1 $?"; }
RA='{"cargo":{"features":["full","test-util"]}}' k tokio rust:.
RA='{"cargo":{"features":["wgsl-in","spv-in","spv-out","msl-out","hlsl-out","glsl-out","wgsl-out","dot-out","serialize","deserialize"],"cfgs":["dot_out","glsl_out","hlsl_out","msl_out","spv_out","wgsl_out"]}}' k naga rust:.
k matplotlib python:matplotlib
k sqlalchemy python:sqlalchemy
echo "all done $(date +%T)"
