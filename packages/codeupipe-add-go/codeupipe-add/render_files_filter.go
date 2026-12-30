// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.

package main

import (
	"context"
	"os"
	"path/filepath"
	"strings"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// RenderFilesFilter gives the text of the two files.
//
// Filter (sync).
//
// Input keys: “kind“, “type_name“, “snake“, “package_name“,
// “module“, “description“, and, for a pipeline of a layout, “calls“ (a
// []LayoutCall).
// Output keys: “component_text“ and “test_text“. With no description, the
// header says “TODO: say what <type_name> does.“ A pipeline with calls gets
// its steps.
type RenderFilesFilter struct{}

// Call fills the template of the kind, and the template of the test.
func (RenderFilesFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
	kind := stringOf(payload, "kind")
	template, known := components[kind]
	if !known {
		return &Refusal{ExitCode: 2, Message: "The kind " + quote(kind) + " has no component in Go."}
	}
	typeName := stringOf(payload, "type_name")
	// The header is a comment of one line, so each line break is a space.
	description := strings.Join(strings.FieldsFunc(stringOf(payload, "description"), isLineBreak), " ")
	if description == "" {
		description = "TODO: say what " + typeName + " does."
	}
	calls, _ := payload.Get("calls").([]LayoutCall)
	if len(calls) > 0 {
		template = pipelineSteps
	}
	values := map[string]string{
		"type_name":    typeName,
		"description":  description,
		"package_name": stringOf(payload, "package_name"),
		"snake":        stringOf(payload, "snake"),
		"module":       moduleOf(payload),
		"calls":        callLines(calls),
	}
	// The test is beside the component, in the package of the component, so it
	// needs no import: a test cannot import its own package.
	payload.Insert("component_text", fill(template, values)).
		Insert("test_text", fill(testTemplateSame, values))
	return nil
}

func isLineBreak(r rune) bool { return r == '\n' || r == '\r' }

// callLines gives the line of each call of a pipeline of a layout. Each step
// is made with no arguments, as each component of phase 1 is: a composite
// literal. A nested pipeline is codeupipe.NewNamedPipeline(...).
func callLines(calls []LayoutCall) string {
	lines := make([]string, 0, len(calls))
	for _, call := range calls {
		arguments := make([]string, 0, len(call.Types))
		for _, typeName := range call.Types {
			if call.Method == "AddPipeline" {
				arguments = append(arguments, "codeupipe.NewNamedPipeline("+typeName+"{})")
			} else {
				arguments = append(arguments, typeName+"{}")
			}
		}
		lines = append(lines, "\tpipeline."+call.Method+"("+strings.Join(arguments, ", ")+")")
	}
	return strings.Join(lines, "\n")
}

// fill replaces each {key} in the template with its value.
func fill(template string, values map[string]string) string {
	for key, value := range values {
		template = strings.ReplaceAll(template, "{"+key+"}", value)
	}
	return template
}

// ModuleOfGoMod gives the module of the text of a go.mod, or "" when it has
// none. It is the text of the “module“ line, without its spaces and its
// quotes.
func ModuleOfGoMod(text string) string {
	for _, line := range strings.Split(text, "\n") {
		fields := strings.Fields(strings.TrimSuffix(line, "\r"))
		if len(fields) >= 2 && fields[0] == "module" {
			return unquote(fields[1])
		}
	}
	return ""
}

// unquote takes the quotes off a Go string, when it has them.
func unquote(s string) string {
	if len(s) < 2 {
		return s
	}
	if s[0] == '"' && s[len(s)-1] == '"' || s[0] == '`' && s[len(s)-1] == '`' {
		return s[1 : len(s)-1]
	}
	return s
}

// moduleOfGoMod gives the module of the text of a go.mod, or "" when it has
// none. It is the text of the “module“ line, without its spaces and its
// quotes.
func moduleOfGoMod(text string) string {
	for _, line := range strings.Split(text, "\n") {
		fields := strings.Fields(strings.TrimSuffix(line, "\r"))
		if len(fields) >= 2 && fields[0] == "module" {
			return unquote(fields[1])
		}
	}
	return ""
}

// moduleOf gives the module of the project: the module key when the caller
// read one, or the module line of the go.mod in the root. A project with no
// go.mod, or without a module line, has no module.
func moduleOf(payload *codeupipe.Payload) string {
	if module := stringOf(payload, "module"); module != "" {
		return module
	}
	text, err := os.ReadFile(filepath.Join(stringOf(payload, "root"), "go.mod"))
	if err != nil {
		return ""
	}
	return moduleOfGoMod(string(text))
}
