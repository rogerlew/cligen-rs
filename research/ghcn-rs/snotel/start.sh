#!/bin/bash
# One run in the current Mac login session. No persistent login item.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
work=$1
bin=$2
label=org.cligen.snotel.bulk
[[ $work == /* && $bin == /* && -x $bin && -s $work/queue ]]
if loaded=$(launchctl print "gui/$(id -u)/$label" 2>/dev/null);then
 if ! grep -Fq "path = $work/$label.plist" <<< "$loaded";then
   echo "Another SNOTEL queue is loaded. Check launchctl print gui/$(id -u)/$label." >&2
   exit 1
 fi
 launchctl kickstart "gui/$(id -u)/$label"
 exit 0
fi
mkdir -p "$work/runner"
cp "$src"/{receive,transfer,partial}.sh "$work/runner/"
cp "$bin" "$work/runner/ghcn-snotel"
src="$work/runner"
bin="$src/ghcn-snotel"
plist="$work/$label.plist"
plutil -create xml1 "$plist"
plutil -insert Label -string "$label" "$plist"
plutil -insert ProgramArguments -array "$plist"
for arg in /bin/bash "$src/receive.sh" "$work" "$bin";do
 plutil -insert ProgramArguments -string "$arg" -append "$plist"
done
plutil -insert RunAtLoad -bool YES "$plist"
plutil -insert StandardOutPath -string "$work/bulk.log" "$plist"
plutil -insert StandardErrorPath -string "$work/bulk.err" "$plist"
launchctl bootstrap "gui/$(id -u)" "$plist"
