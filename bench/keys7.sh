#!/bin/bash
# Round 7: the answer keys of the nine C++ development projects (key for `always_inline`: see RULES7.md). Written next to the old ones as NAME.k7.json
cd "$(dirname "$0")/work"; ulimit -v 14000000; W=$PWD; T=$W/r5/gtest/gtest-1.11.0; GI="-I$T/googletest/include -I$T/googlemock/include"
k() { local p=$1; shift; python3 -I ../cppkey.py $p $p.k7.json g++ "$@"; }
A=$W/r5/cpp; for p in tinyxml2 pugixml; do k r5/cpp/$p -std=c++17 -I$A/$p -I$A/$p/src; done
k r5/cpp/jsoncpp -std=c++17 -I$A/jsoncpp/include
k r5/cpp/yamlcpp -std=c++17 -include cstdint -I$A/yamlcpp/include -I$A/yamlcpp/src -I$A/yamlcpp/test $GI
k r5/cpp/leveldb -std=c++17 -I$A/leveldb/include -I$A/leveldb -DLEVELDB_PLATFORM_POSIX=1 $GI
k r6/cpp/re2 -I. -Ire2/fuzzing/compiler-rt/include
k r6/cpp/sqlitecpp -include cstdint -Iinclude -Isqlite3 $GI
k r6/cpp/cxxopts -include cstdint -Iinclude
k r6/cpp/benchmark -Iinclude -Isrc -Itest -DHAVE_STD_REGEX -DHAVE_STEADY_CLOCK -DBENCHMARK_STATIC_DEFINE $GI
