// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

// codeupipe-compile PATH... PIPELINE [--out FILE] [--package NAME]
//
// Writes the pipeline PIPELINE (the name of its type) from the Go files under
// the paths as plain Go, to FILE or to stdout. Exit code: 0 the code is
// written, 1 the pipeline is refused (the message names the place and the
// fix), 2 the command could not run. Nothing is written on 1 or 2.
package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	codeupipecompile "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go"
)

const usage = "Usage: codeupipe-compile PATH... PIPELINE [--out FILE] [--package NAME]"

func main() {
	os.Exit(run(os.Args[1:]))
}

// cup: allow-plain the entry of the program: it reads the arguments and writes the file
func run(args []string) int {
	var rest []string
	out, pkg := "", ""
	for i := 0; i < len(args); i++ {
		if (args[i] == "--out" || args[i] == "--package") && i+1 < len(args) {
			if args[i] == "--out" {
				out = args[i+1]
			} else {
				pkg = args[i+1]
			}
			i++
			continue
		}
		rest = append(rest, args[i])
	}
	if len(rest) < 2 {
		fmt.Fprintln(os.Stderr, usage)
		return 2
	}
	if pkg == "" {
		pkg = packageOf(out)
	}
	module, err := codeupipecompile.Compile(rest[:len(rest)-1], rest[len(rest)-1], pkg)
	var refusal *codeupipecompile.Refusal
	switch {
	case errors.As(err, &refusal):
		fmt.Fprintln(os.Stderr, refusal)
		return 1
	case err != nil:
		fmt.Fprintln(os.Stderr, err)
		return 2
	case out == "":
		fmt.Print(module)
	default:
		if err := os.WriteFile(out, []byte(module), 0o644); err != nil {
			fmt.Fprintln(os.Stderr, err)
			return 2
		}
	}
	return 0
}

// packageOf names the package after the folder of the file, as Go does.
// cup: allow-plain the entry of the program: it reads the arguments and writes the file
func packageOf(out string) string {
	if out == "" {
		return "compiled"
	}
	full, err := filepath.Abs(out)
	if err != nil {
		return "compiled"
	}
	name := strings.Map(func(c rune) rune {
		if c == '-' || c == '.' || c == ' ' {
			return '_'
		}
		return c
	}, filepath.Base(filepath.Dir(full)))
	return name
}
