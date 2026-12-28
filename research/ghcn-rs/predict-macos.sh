#!/bin/sh
# Isolate candidate inference from private development and source files.
set -eu
test "$#" -eq 4 || { echo 'usage: predict-macos.sh BINARY FIXTURE NEW_DIRECTORY SCOPE' >&2; exit 2; }
exe=$(realpath "$1")
inputs=$(realpath "$2/inputs")
parent=$(realpath "$(dirname "$3")")
name=$(basename "$3")
case "$name" in ''|*[!A-Za-z0-9_-]*) exit 2;; esac
dest="$parent/$name"
test ! -e "$dest" && test ! -e "$dest.building" || exit 2
profile='(version 1)
(allow default)
(deny network* file-write*)
(deny file-read-data (subpath "/Users") (subpath "/Volumes") (subpath "/private/tmp")
  (subpath "/System/Volumes/Data/Users") (subpath (param "FIXTURE")))
(allow file-read-data (literal (param "EXE")) (subpath (param "INPUT")))
(allow file-read-data file-write* (subpath (param "STAGE")) (subpath (param "OUT")))'
exec /usr/bin/sandbox-exec -D "FIXTURE=$(realpath "$2")" -D "EXE=$exe" -D "INPUT=$inputs" -D "STAGE=$dest.building" -D "OUT=$dest" -p "$profile" "$exe" predict "$inputs" "$dest" "$4"
