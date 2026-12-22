import MathLexEval
import XCTest

/// Pieces of mathlex's JSON format for building test expressions.
enum AST {
    static func variable(_ name: String) -> String {
        #"{"kind":"Variable","value":"\#(name)"}"#
    }

    static func integer(_ value: Int) -> String {
        #"{"kind":"Integer","value":\#(value)}"#
    }

    static func binary(_ op: String, _ left: String, _ right: String) -> String {
        #"{"kind":"Binary","value":{"op":{"kind":"\#(op)"},"left":\#(left),"right":\#(right)}}"#
    }

    static func function(_ name: String, _ argument: String) -> String {
        #"{"kind":"Function","value":{"name":"\#(name)","args":[\#(argument)]}}"#
    }
}

final class MathEvaluatorTests: XCTestCase {
    func testRealResultAndIntrospection() throws {
        let sum = AST.binary("Add", AST.variable("x"), AST.variable("y"))
        let expr = try MathEvaluator.compile(json: sum)
        XCTAssertEqual(expr.argumentNames, ["x", "y"])
        XCTAssertFalse(expr.isComplex)

        let result = try MathEvaluator.evaluate(expr, args: ["x": .scalar(5), "y": .scalar(2)])
        XCTAssertFalse(result.isComplex)
        XCTAssertEqual(result.realPart, 7)
    }

    func testConstantsAreSubstituted() throws {
        let product = AST.binary("Mul", AST.variable("a"), AST.variable("x"))
        let expr = try MathEvaluator.compile(json: product, constants: ["a": 3])
        XCTAssertEqual(expr.argumentNames, ["x"])
        XCTAssertEqual(try MathEvaluator.evaluate(expr, args: ["x": .scalar(2)]).realPart, 6)
    }

    func testComplexResult() throws {
        let expr = try MathEvaluator.compile(json: AST.function("sqrt", AST.variable("x")))
        let result = try MathEvaluator.evaluate(expr, args: ["x": .scalar(-4)])
        XCTAssertTrue(result.isComplex)
        XCTAssertEqual(result.realPart, 0)
        XCTAssertEqual(result.imaginaryPart, 2)
    }

    func testResultsSurviveACodableRoundTrip() throws {
        let results = [MathEvalResult.real(1.5), .complex(re: 1, im: -2)]
        let data = try JSONEncoder().encode(results)
        let back = try JSONDecoder().decode([MathEvalResult].self, from: data)
        XCTAssertEqual(back.map(\.realPart), [1.5, 1])
        XCTAssertEqual(back.map(\.imaginaryPart), [0, -2])
    }

    func testArraysGiveEveryCombinationInRowMajorOrder() throws {
        let sum = AST.binary("Add", AST.variable("x"), AST.variable("y"))
        let expr = try MathEvaluator.compile(json: sum)
        let args: [String: MathEvaluator.Argument] = ["x": .array([1, 2]), "y": .array([10, 20, 30])]
        let handle = try MathEvaluator.createHandle(expr, args: args)
        XCTAssertEqual(handle.shape, [2, 3])
        XCTAssertEqual(handle.count, 6)
        XCTAssertEqual(try handle.toArray().map(\.realPart), [11, 21, 31, 12, 22, 32])
    }

    func testRustErrorsArriveAsMathEvalError() throws {
        XCTAssertThrowsError(try MathEvaluator.compile(json: "{}")) { error in
            XCTAssertTrue(error is MathEvalError, "\(type(of: error))")
        }

        let quotient = AST.binary("Div", AST.integer(1), AST.variable("x"))
        let expr = try MathEvaluator.compile(json: quotient)
        XCTAssertThrowsError(try MathEvaluator.evaluate(expr, args: ["x": .scalar(0)])) { error in
            XCTAssertEqual((error as? MathEvalError)?.message, "division by zero")
        }
    }

    func testIteratorReportsErrorsPerElement() throws {
        let quotient = AST.binary("Div", AST.integer(1), AST.variable("x"))
        let expr = try MathEvaluator.compile(json: quotient)
        let handle = try MathEvaluator.createHandle(expr, args: ["x": .array([2, 0, 4])])
        let results = Array(handle.makeIterator())
        XCTAssertEqual(results.count, 3)
        XCTAssertEqual(try results[0].get().realPart, 0.5)
        XCTAssertThrowsError(try results[1].get()) { error in
            XCTAssertEqual((error as? MathEvalError)?.message, "division by zero")
        }
        XCTAssertEqual(try results[2].get().realPart, 0.25)
    }
}
