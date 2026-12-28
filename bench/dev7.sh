#!/bin/bash
# Round 7: score a binary on the development projects.   dev7.sh BINARY [-v] [project...]
cd "$(dirname "$0")/work"; B=$(realpath "$OLDPWD/$1" 2>/dev/null || realpath "$1"); shift; V=; [ "$1" = -v ] && { V=-v; shift; }
S=${STRICT:+--strict}; for p in ${@:-tinyxml2 pugixml jsoncpp yamlcpp leveldb re2 sqlitecpp cxxopts benchmark WebServer WiFi Update Preferences HTTPClient}; do d=$(ls -d r5/cpp/$p r6/cpp/$p r5/esp/$p 2>/dev/null); K=$d.k7.json; [ -f $K ] || K=$d.json
  echo "$p: $(python3 -I ../cppkey.py --score $d $K $B $V $S)"; done
