// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import "context"

// TypeKeysFilter gives each key the type of its field: it goes through the
// steps once and keeps what they show. A key that no place shows a type for
// (only tested with Has, or passed on) holds any value.
//
// Reads Plan and Info. Writes Keys.
type TypeKeysFilter struct{}

func (TypeKeysFilter) Call(ctx context.Context, run *CompileRun) error {
	run.Keys = &Keys{}
	writer := &stepWriter{run: run, uses: &ModuleUses{Imports: map[string]string{}}, typing: true}
	if _, err := writer.pipeline(run.Plan); err != nil {
		return err
	}
	for _, key := range run.Keys.All {
		if key.Type == "" {
			key.Type = "any"
		}
	}
	return nil
}
