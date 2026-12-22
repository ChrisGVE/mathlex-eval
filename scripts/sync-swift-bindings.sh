#!/bin/bash
# Copy the bindings swift-bridge generated into the Swift package.
#
# Run from the repository root after a build with the `ffi` feature. The
# generated Swift files do not import the C module that declares the functions
# they call, so the import is added here.
set -euo pipefail

HEADERS="Sources/MathLexEvalBridge/include"
SWIFT="Sources/MathLexEvalRust"

cp generated/SwiftBridgeCore.h "$HEADERS/"
cp generated/mathlex-eval/mathlex-eval.h "$HEADERS/"

for file in generated/SwiftBridgeCore.swift generated/mathlex-eval/mathlex-eval.swift; do
	{
		echo "import MathLexEvalBridge"
		echo
		cat "$file"
	} >"$SWIFT/$(basename "$file")"
done
