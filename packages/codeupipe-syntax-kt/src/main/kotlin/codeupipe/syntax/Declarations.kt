// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** A parameter of a function or of a constructor. property: it has val or var. */
class Parameter(
    val name: String,
    val nameAt: Int,
    val type: Range,
    /** The default value, without its "=". */
    val value: Range,
    val modifiers: List<String>,
) {
    val property: Boolean get() = "val" in modifiers || "var" in modifiers
}

class Function(
    val name: String,
    val nameAt: Int,
    /** From the first modifier to the end of the body. */
    val all: Range,
    val modifiers: List<String>,
    /** The type before the name of an extension: "Payload" in "fun Payload.price()". */
    val receiver: Range,
    val parameters: List<Parameter>,
    val result: Range,
    /** Inside of the braces, or the expression after "=". Null for one with no body. */
    val body: Range?,
    val isExpression: Boolean,
)

class Variable(
    val name: String,
    val nameAt: Int,
    val all: Range,
    val modifiers: List<String>,
    val type: Range,
    /** After "=" or after "by". It is empty when there is none. */
    val value: Range,
    /** The code of get and set. */
    val accessors: Range,
) {
    val isConstant: Boolean get() = "val" in modifiers && accessors.isEmpty
}

/** An entry of the list after ":": "Filter", "Pipeline()", "FilterOf<Order>". */
class Supertype(
    /** The name with no arguments and with no package. */
    val name: String,
    /** The name as it is written, with its package when it has one: "codeupipe.Filter". */
    val path: String,
    val all: Range,
)

/** A class, an interface or an object. */
class Type(
    val name: String,
    val nameAt: Int,
    /** "class", "interface" or "object". */
    val keyword: String,
    val all: Range,
    val modifiers: List<String>,
    val isGeneric: Boolean,
    /** Of the primary constructor. */
    val parameters: List<Parameter>,
    val supertypes: List<Supertype>,
    /** From ":" to the body. */
    val supertypeClause: Range,
    /** Inside of the braces. */
    val body: Range,
    val functions: List<Function>,
    val variables: List<Variable>,
    val types: List<Type>,
    val initializers: List<Range>,
    val constructors: List<Function>,
)

/** A typealias, which is its name and all of it. */
class Alias(val name: String, val all: Range)

/** import a.b.C as D: path is "a.b.C", or "a.b.*", and name is "D". */
class Import(val path: String, val name: String)

/** What the top level of a file declares. */
class Declarations(
    val packageName: String,
    val imports: List<Import>,
    val types: List<Type>,
    val functions: List<Function>,
    val variables: List<Variable>,
    val aliases: List<Alias>,
)
