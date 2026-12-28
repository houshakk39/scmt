#!/bin/bash
# Round 7: keys of the four held-out projects and the one run of the old and the frozen new binary.   held7.sh keys | score [-v] BINARY
cd "$(dirname "$0")/work"; ulimit -v 14000000; W=$PWD; D=$W/r7/dep; T=$W/r5/gtest/gtest-1.11.0; GI="-I$T/googletest/include -I$T/googlemock/include"; BM=-I$W/r6/cpp/benchmark/include
C="-DCATCH_CONFIG_NO_POSIX_SIGNALS -I$D"; k() { local p=r7/cpp/$1; shift; echo "$p: $(python3 -I ../cppkey.py $p $p.k7.json g++ -std=c++17 "$@" 2>&1 | tail -3 | cut -c1-300)"; }
if [ "$1" = keys ]; then
  k snappy -DHAVE_CONFIG_H -I. $GI $BM; k dconv -I. -Itest; k cli11 -Iinclude -Itests $C; k spdlog -DSPDLOG_COMPILED_LIB -Iinclude $C -I$D/spdlog $BM
else shift; V=; [ "$1" = -v ] && { V=-v; shift; }; for p in snappy dconv cli11 spdlog; do echo "$p: $(python3 -I ../cppkey.py --score r7/cpp/$p r7/cpp/$p.k7.json $1 $V ${STRICT:+--strict})"; done; fi
