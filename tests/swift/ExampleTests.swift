import XCTest

@testable import MathLexEvalExamples

/// The examples print their results; here they only have to run without error.
final class ExampleTests: XCTestCase {
    func testBasicEval() throws { try basicEvalExample() }
    func testBroadcasting() throws { try broadcastingExample() }
    func testStreamingEval() throws { try streamingEvalExample() }
}
