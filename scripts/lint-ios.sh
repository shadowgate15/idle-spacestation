#!/usr/bin/env bash
# Compiles and lints the mobile app's iPhone code, on Linux as well as on a Mac.
# It doesn't link or run the app, so it can't find a crash on opening.
set -euo pipefail
cd "$(dirname "$0")/.."

rustup target add aarch64-apple-ios

# One dependency, objc2-exception-helper, compiles Objective-C, which needs Apple's SDK. It skips that
# when it thinks it is on docs.rs, and only linking would miss it. A Mac has the SDK, and must not skip
# it, because its real builds may reuse the result.
if ! command -v xcrun >/dev/null; then
    export DOCS_RS=1
fi

cargo clippy -p mobile --target aarch64-apple-ios --locked -- -D warnings
