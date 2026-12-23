// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"context"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"strings"
)

// ReadSourcesFilter reads the Go files under the paths. Test files are left
// out. All the files are of one package.
//
// Reads Paths. Writes Fset, Files and Sources.
type ReadSourcesFilter struct{}

func (ReadSourcesFilter) Call(ctx context.Context, run *CompileRun) error {
	run.Fset = token.NewFileSet()
	run.Sources = map[string][]byte{}
	for _, path := range run.Paths {
		names := []string{path}
		info, err := os.Stat(path)
		if err != nil {
			return err
		}
		if info.IsDir() {
			if names, err = filepath.Glob(filepath.Join(path, "*.go")); err != nil {
				return err
			}
		}
		for _, name := range names {
			if strings.HasSuffix(name, "_test.go") {
				continue
			}
			source, err := os.ReadFile(name)
			if err != nil {
				return err
			}
			file, err := parser.ParseFile(run.Fset, name, source, parser.ParseComments)
			if err != nil {
				return &Refusal{Message: err.Error()}
			}
			if len(run.Files) > 0 && run.Files[0].Name.Name != file.Name.Name {
				return refuse(run.Fset, file.Name.Pos(),
					"the paths hold two packages (%s and %s). Give the files of one package",
					run.Files[0].Name.Name, file.Name.Name)
			}
			run.Files = append(run.Files, file)
			run.Sources[name] = source
		}
	}
	if len(run.Files) == 0 {
		return &Refusal{Message: "no Go file under the paths"}
	}
	return nil
}
