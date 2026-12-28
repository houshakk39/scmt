# usage: platkeys.sh SET NAME PKG   answer keys of a Python project as seen on Windows and macOS, built in a copy
cd "$(dirname "$0")"; . ./envb.sh
for o in Windows Darwin; do n="$2-$o"; d="work/plat/$n"; mkdir -p work/plat; cp -r "work/$1/$2" "$d"; echo "{\"pythonPlatform\":\"$o\"}" > "$d/pyrightconfig.json"; key "plat/$n" "python:$3" && mv "keys/$n.json" "keys/$2@$o.json"; done
