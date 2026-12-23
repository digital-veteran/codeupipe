// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

// Package codeupipecompile writes a codeupipe pipeline in Go as plain Go: a
// struct with one field for each key that the steps use, and one function
// for each step, with no codeupipe. It reads the source and does not run it.
//
// The rule: code that compiles gives the same output as the pipeline. A
// pipeline for which the compiler cannot keep that rule is refused, with the
// place named.
package codeupipecompile
