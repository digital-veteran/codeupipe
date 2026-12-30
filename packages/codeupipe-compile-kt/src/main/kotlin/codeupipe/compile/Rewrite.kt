// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Range

/** A part of a file, with some of its tokens changed. */
class Rewrite(private val file: SourceFile, private val all: Range) {
    private class Edit(val from: Int, val to: Int, val text: String, val tokens: Range)

    private val edits = ArrayList<Edit>()

    fun has(token: Int): Boolean = edits.any { token in it.tokens }

    /** The tokens of range become text. */
    // cup: allow-plain part of LowerStepsFilter: the changed text
    fun put(range: Range, text: String) {
        if (!range.isEmpty) edits.add(Edit(file.code.at(range.first).offset, file.code.at(range.last - 1).end, text, range))
    }

    /** The tokens of range go away, with the space after them. */
    // cup: allow-plain part of LowerStepsFilter: the changed text
    fun drop(range: Range) {
        if (!range.isEmpty) edits.add(Edit(file.code.at(range.first).offset, file.code.at(range.last).offset, "", range))
    }

    /** The tokens from first go away, with the space before the token next, and text comes in their place. */
    fun putUpTo(first: Int, next: Int, text: String) {
        edits.add(Edit(file.code.at(first).offset, file.code.at(next).offset, text, Range(first, next)))
    }

    /** The code after the token last goes away, to the end of range, and text comes in its place. A comment there goes too. */
    fun putAfter(last: Int, range: Range, text: String) {
        edits.add(Edit(file.code.at(last).end, file.code.at(range.last - 1).end, text, range))
    }

    fun before(token: Int, text: String) {
        val at = file.code.at(token).offset
        edits.add(Edit(at, at, text, Range(token, token)))
    }

    // cup: allow-plain part of LowerStepsFilter: the changed text
    fun text(): String {
        val out = StringBuilder()
        var offset = file.code.at(all.first).offset
        for (edit in edits.sortedWith(compareBy({ it.from }, { it.to }))) {
            out.append(file.code.text, offset, edit.from).append(edit.text)
            offset = edit.to
        }
        return out.append(file.code.text, offset, file.code.at(all.last - 1).end).toString()
    }
}
