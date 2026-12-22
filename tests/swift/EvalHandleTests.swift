import MathLexEval
import XCTest

/// A handle can be consumed once. Any further use must fail cleanly.
final class EvalHandleTests: XCTestCase {
    private func handle(_ x: MathEvaluator.Argument) throws -> EvalHandle {
        let expr = try MathEvaluator.compile(json: AST.variable("x"))
        return try MathEvaluator.createHandle(expr, args: ["x": x])
    }

    private func assertConsumed<T>(
        _ use: @autoclosure () throws -> T, line: UInt = #line
    ) {
        XCTAssertThrowsError(try use(), line: line) { error in
            XCTAssertEqual(
                (error as? MathEvalError)?.message, "handle already consumed", line: line)
        }
    }

    func testScalarTwiceThrows() throws {
        let handle = try handle(.scalar(5))
        XCTAssertEqual(try handle.scalar().realPart, 5)
        assertConsumed(try handle.scalar())
        assertConsumed(try handle.toArray())
    }

    func testToArrayTwiceThrows() throws {
        let handle = try handle(.array([1, 2, 3]))
        XCTAssertEqual(try handle.toArray().count, 3)
        assertConsumed(try handle.toArray())
    }

    func testSecondIteratorYieldsOneFailure() throws {
        let handle = try handle(.array([1, 2, 3]))
        XCTAssertEqual(Array(handle.makeIterator()).count, 3)

        let second = Array(handle.makeIterator())
        XCTAssertEqual(second.count, 1)
        assertConsumed(try second[0].get())
    }

    func testShapeAndCountStayAvailable() throws {
        let handle = try handle(.array([1, 2, 3]))
        _ = try handle.toArray()
        XCTAssertEqual(handle.shape, [3])
        XCTAssertEqual(handle.count, 3)
        XCTAssertFalse(handle.isEmpty)
    }

    func testConcurrentUseConsumesOnce() throws {
        let handle = try handle(.scalar(5))
        let lock = NSLock()
        var successes = 0
        DispatchQueue.concurrentPerform(iterations: 32) { _ in
            if (try? handle.scalar()) != nil {
                lock.withLock { successes += 1 }
            }
        }
        XCTAssertEqual(successes, 1)
    }
}
