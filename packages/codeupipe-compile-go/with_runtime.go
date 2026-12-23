// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import "go/types"

// withRuntime imports the runtime from the stub, and every other package as
// Go does.
type withRuntime struct {
	runtime  *types.Package
	standard types.Importer
}

// cup: allow-plain the importer interface of go/types
func (i withRuntime) Import(path string) (*types.Package, error) {
	if path == runtimePath {
		return i.runtime, nil
	}
	return i.standard.Import(path)
}
