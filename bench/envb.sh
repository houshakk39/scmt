S=/tmp/claude-1000/s/073280032569/scratchpad
export PYRIGHT="/opt/node/bin/node $(ls $S/tools/home/.cache/uv/archive-v0/*/lib/python3.13/site-packages/pyright/dist/dist/pyright-langserver.js | head -1) --stdio" CARGO_NET_OFFLINE=true PATH=$HOME/.cargo/bin:/opt/node/bin:$PATH
key(){ timeout 280 python3 -I truth.py work/$1 keys/$(basename $1).json "${@:2}" || echo "FAILED $1 $?"; }
export TOOLS=$HOME/.local/opt RUN=$S/run; mkdir -p "$RUN"
