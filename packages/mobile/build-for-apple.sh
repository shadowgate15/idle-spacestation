#!/bin/bash
# Builds the iPhone and iPad app that an upload to Apple starts from, and checks what Apple would
# otherwise reject it for. It neither signs nor uploads it. See README.md.
set -euo pipefail
cd "$(dirname "$0")/../.."

fail() {
    echo "FAILED: $*" >&2
    exit 1
}

dx build -p mobile --ios --release --target aarch64-apple-ios --locked
app="target/dx/mobile/release/ios/Mobile.app"
info="$app/Info.plist"
privacy="$app/PrivacyInfo.xcprivacy"

value() {
    plutil -extract "$1" raw "$2"
}

# Xcode adds these to an app it builds, and Apple looks for them.
sdk="$(xcrun --sdk iphoneos --show-sdk-version)"
sdk_build="$(xcrun --sdk iphoneos --show-sdk-build-version)"
xcode="$(dirname "$(xcode-select --print-path)")/Info.plist"
stamp() {
    plutil -replace "$1" -string "$2" "$info"
}
stamp BuildMachineOSBuild "$(sw_vers -buildVersion)"
stamp DTCompiler com.apple.compilers.llvm.clang.1_0
stamp DTPlatformBuild "$sdk_build"
stamp DTPlatformName iphoneos
stamp DTPlatformVersion "$sdk"
stamp DTSDKBuild "$sdk_build"
stamp DTSDKName "iphoneos$sdk"
stamp DTXcode "$(value DTXcode "$xcode")"
stamp DTXcodeBuild "$(xcodebuild -version | awk '/Build version/ { print $3 }')"
plutil -lint "$info" "$privacy"

executable="$app/$(value CFBundleExecutable "$info")"
[[ "$(lipo -archs "$executable")" == arm64 ]] || fail "the app isn't built for a real device"
oldest="$(xcrun vtool -show-build "$executable" | awk '$1 == "minos" || $1 == "version" { print $2; exit }')"
[[ "$oldest" == "$(value MinimumOSVersion "$info")" ]] ||
    fail "the code is built for iOS $oldest, but Info.plist says $(value MinimumOSVersion "$info")"

# Apple takes apps built with the iOS 27 SDK or later from April 2027. Cargo may also reuse code that an
# older Xcode linked.
linked="$(xcrun vtool -show-build "$executable" | awk '$1 == "sdk" { print $2; exit }')"
[[ "$linked" == "$sdk" ]] || fail "the code was linked with the iOS $linked SDK, but Xcode has $sdk. Run cargo clean"
((${sdk%%.*} >= 27)) || fail "Apple needs the iOS 27 SDK or later, but Xcode has $sdk"

assets="$(xcrun assetutil --info "$app/Assets.car")"
for name in "$(value CFBundleIcons.CFBundlePrimaryIcon.CFBundleIconName "$info")" \
    "$(value UILaunchScreen.UIColorName "$info")"; do
    grep -q "\"Name\" : \"$name\"" <<<"$assets" || fail "Assets.car has no $name"
done

# The kinds of function that need a reason, from Apple's list. See PrivacyInfo.xcprivacy.
calls="$(nm -u "$executable")"
check_reason() {
    local category="NSPrivacyAccessedAPICategory$1" used
    used="$(grep -E "^ *($2)(\\\$.*)?$" <<<"$calls" | tr -d ' ' | tr '\n' ' ' || true)"
    if [[ -n "$used" ]] && ! grep -q "$category<" "$privacy"; then
        fail "the app uses $used, so PrivacyInfo.xcprivacy needs a reason for $category"
    fi
}
check_reason FileTimestamp '_(stat|fstat|fstatat|lstat|f?getattrlist|getattrlist(at|bulk))|_NSFile(Creation|Modification)Date|_NSURL(Creation|ContentModification)DateKey'
check_reason SystemBootTime '_mach_absolute_time'
check_reason DiskSpace '_f?statv?fs|_NSFileSystem(Free)?Size|_NSURLVolume(Available|Total)Capacity.*'
check_reason UserDefaults '_OBJC_CLASS_\$_NSUserDefaults'
# Rust looks Objective-C classes and methods up by name, so they aren't among the calls.
names="$(strings - "$executable")"
check_name() {
    if grep -qE "$2" <<<"$names" && ! grep -q "NSPrivacyAccessedAPICategory$1<" "$privacy"; then
        fail "the app names $2, so PrivacyInfo.xcprivacy needs a reason for NSPrivacyAccessedAPICategory$1"
    fi
}
check_name SystemBootTime systemUptime
check_name UserDefaults NSUserDefaults
check_name ActiveKeyboards activeInputModes
check_name FileTimestamp 'NSFile(Creation|Modification)Date|NSURL(Creation|ContentModification)DateKey|fileModificationDate'
check_name DiskSpace 'NSFileSystem(Free)?Size|NSURLVolume[A-Za-z]*Capacity'

echo "PASSED: version $(value CFBundleShortVersionString "$info"), build $(value CFBundleVersion "$info"), ready to sign: $app"
