#!/bin/bash
sed 's/answers \([0-9]*\).*| found [^=]*= \([0-9.]*\)%.*wrong [^=]*= \([0-9.]*\)%.*silently[^=]*= \([0-9.]*\)%.*needless[^=]*= \([0-9.]*\)%.*itself[^=]*= \([0-9.]*\)%.*length \([0-9]*\).*/n \1 found \2 wrong \3 silent \4 needless \5 direct \6 len \7/' "$@"
