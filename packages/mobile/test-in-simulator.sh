#!/bin/bash
# Tests a built iPhone app in a simulator that nothing else can reach. See README.md.
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
    echo "usage: $0 <path to the built .app> [screenshot.png]" >&2
    exit 2
fi

fail() {
    echo "FAILED: $*" >&2
    exit 1
}

[[ -f "$1/Info.plist" ]] || fail "$1 is not a built app"
target="$(cd "$(dirname "$0")/../.." && pwd)/target"
screenshot="${2:-$target/simulator-screenshot.png}"
mkdir -p "$target"
launch_screenshot="${screenshot%.png}-launch.png"
reopened_screenshot="${screenshot%.png}-reopened.png"
rm -f "$screenshot" "$launch_screenshot" "$reopened_screenshot" # so a failed test can't leave an earlier build's picture
work="$(mktemp -d "$target/private-simulator.XXXXXX")"
devices="$work/devices"
mkdir "$devices"
id=""

# A simulator in its own device set is out of reach of `booted`, which is what `dx serve` installs to.
simctl() {
    xcrun simctl --set "$devices" "$@"
}

clean_up() {
    local status=$?
    trap - EXIT
    trap '' INT TERM HUP # stopping halfway would leave the simulator behind
    if [[ -n "$id" ]]; then
        simctl shutdown "$id" 2>/dev/null || true # already off if it never booted
        if ! simctl delete "$id"; then
            echo "Could not delete simulator $id. It is still in $devices" >&2
            exit 1
        fi
    fi
    rm -rf "$work"
    exit "$status"
}
trap clean_up EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

# A copy, because building again while this runs would change the original.
app="$work/$(basename "$1")"
cp -R "$1" "$app"
bundle_id="$(plutil -extract CFBundleIdentifier raw "$app/Info.plist")"

check_installed_build() {
    local when="$1" installed
    installed="$(simctl get_app_container "$id" "$bundle_id" app)" || fail "$when, the app is not installed"
    diff -rq "$app" "$installed" >&2 || fail "$when, the installed build is not the one being tested"
    echo "$when, the installed build is the one being tested"
}

id="$(simctl create "Private test" "iPhone 16")"
echo "Starting simulator $id"
simctl bootstatus "$id" -b >/dev/null
simctl install "$id" "$app"
check_installed_build "Before the test"

# The system shows the launch screen until the app draws, and this keeps the app from starting to.
simctl launch --wait-for-debugger "$id" "$bundle_id" >/dev/null
sleep 5
simctl io "$id" screenshot "$launch_screenshot"
simctl terminate "$id" "$bundle_id"

launched="$(simctl launch "$id" "$bundle_id")" # "<bundle id>: <process id>"
sleep 30 # for the game to draw itself, which is slow when several simulators are starting
simctl io "$id" screenshot "$screenshot"

# iOS may end the page's process while the player is in another app. The game has to open it again.
page() {
    ps -axo pid=,ppid=,comm= | awk -v simulator="$(pgrep -f "launchd_sim.*$id")" \
        '$2 == simulator && /WebKit\.WebContent$/ { print $1 }'
}
ended="$(page)"
[[ "$ended" =~ ^[0-9]+$ ]] || fail "the game should have one page, but has: ${ended:-none}"
simctl launch "$id" com.apple.Preferences >/dev/null
sleep 3
kill -9 "$ended"
sleep 2
simctl launch "$id" "$bundle_id" >/dev/null
sleep 15
[[ -n "$(page)" ]] || fail "the game's page was not opened again after it ended"
simctl io "$id" screenshot "$reopened_screenshot"

check_installed_build "After the test"
kill -0 "${launched##*: }" 2>/dev/null || fail "the app opened, then closed"
echo "PASSED: the app opened and stayed open. Check the screenshots: $launch_screenshot, $screenshot and $reopened_screenshot"
