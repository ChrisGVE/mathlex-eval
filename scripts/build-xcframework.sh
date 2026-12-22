#!/bin/bash
set -euo pipefail

PROJECT_DIR=$(pwd)
BUILD_DIR="$PROJECT_DIR/target/xcframework"
FRAMEWORK_NAME="MathLexEval"
LIB_NAME="libmathlex_eval"

# Clean
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR"

echo "Building Rust library for all Apple targets..."

# Build for all targets with FFI and serde
cargo build --release --features "ffi,serde" --target aarch64-apple-ios
cargo build --release --features "ffi,serde" --target aarch64-apple-ios-sim
cargo build --release --features "ffi,serde" --target x86_64-apple-ios
cargo build --release --features "ffi,serde" --target aarch64-apple-darwin
cargo build --release --features "ffi,serde" --target x86_64-apple-darwin

echo "Copying the generated bindings into the Swift package"
"$PROJECT_DIR/scripts/sync-swift-bindings.sh"

# Create fat library for iOS Simulator (arm64 + x86_64)
echo "Creating fat library for iOS Simulator..."
lipo -create \
	"target/aarch64-apple-ios-sim/release/${LIB_NAME}.a" \
	"target/x86_64-apple-ios/release/${LIB_NAME}.a" \
	-output "$BUILD_DIR/${LIB_NAME}-ios-sim.a"

# Create fat library for macOS (arm64 + x86_64)
echo "Creating fat library for macOS..."
lipo -create \
	"target/aarch64-apple-darwin/release/${LIB_NAME}.a" \
	"target/x86_64-apple-darwin/release/${LIB_NAME}.a" \
	-output "$BUILD_DIR/${LIB_NAME}-macos.a"

# Create XCFramework
echo "Creating XCFramework..."
xcodebuild -create-xcframework \
	-library "target/aarch64-apple-ios/release/${LIB_NAME}.a" \
	-headers generated/mathlex-eval \
	-library "$BUILD_DIR/${LIB_NAME}-ios-sim.a" \
	-headers generated/mathlex-eval \
	-library "$BUILD_DIR/${LIB_NAME}-macos.a" \
	-headers generated/mathlex-eval \
	-output "$BUILD_DIR/$FRAMEWORK_NAME.xcframework"

echo "XCFramework created at $BUILD_DIR/$FRAMEWORK_NAME.xcframework"
