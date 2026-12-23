// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import "strconv"

// contractSupport is the part of a module that has a step contract.
const contractSupport = `// StepContractError says that a condition of a step contract was false.
type StepContractError struct {
	Step      string // the label of the step, or of the pipeline
	Side      string // "requires" or "ensures"
	Condition string
}

func (e *StepContractError) Error() string {
	return e.Step + " " + e.Side + " " + e.Condition
}

`

// failedSupport is for a pipeline that has a step contract itself.
const failedSupport = `func (w cupWatch) failed(err error) error {
	for _, observer := range w.observers {
		observer.OnError(w.ctx, "", err, w.data)
	}
	return err
}

`

// isSupport is for a condition about the type of an any field.
const isSupport = `// cupIs is true for a key that is there with a value of the type T.
func cupIs[T any](o Opt[any]) bool {
	_, is := o.Value.(T)
	return o.Set && is
}

`

// conditions writes the functions that the conditions need.
// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) conditions(units []*StepUnit) error {
	for _, unit := range units {
		if err := w.unit(unit, false); err != nil {
			return err
		}
	}
	return nil
}

// ask writes the question of a KeyPredicate. A field that has the type asks
// only if the key is there.
// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) ask(test *KeyTest) string {
	key := w.run.Keys.of(test.Name)
	wanted := keyFields[test.Type]
	if w.typing && wanted != "" {
		key.ask(wanted)
	}
	field := "payload." + key.Field
	switch {
	case wanted == "" || wanted == key.Type && wanted != "any":
		return field + ".Set"
	case wanted == "any":
		return "(" + field + ".Set && " + field + ".Value == nil)"
	}
	w.uses.Is = true
	return "cupIs[" + wanted + "](" + field + ")"
}

// checked writes the function of a step with the checks around it.
// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) checked(step *PlannedStep) error {
	if err := w.conditions(step.Contract.Requires); err != nil {
		return err
	}
	if err := w.conditions(step.Contract.Ensures); err != nil {
		return err
	}
	w.uses.Contract = true
	inner := step.Func + "(ctx, payload)"
	step.Func = "cupChecked" + step.Unit.Name
	body := checks(step.Contract.Requires, step.Label, "requires", "return ", "")
	if len(step.Contract.Ensures) == 0 {
		body += "return " + inner + "\n"
	} else {
		body += "if err := " + inner + "; err != nil {\nreturn err\n}\n" +
			checks(step.Contract.Ensures, step.Label, "ensures", "return ", "") + "return nil\n"
	}
	w.funcs = append(w.funcs, "func "+step.Func+"(ctx context.Context, payload *"+dataName(w.run.Pipeline)+") error {\n"+body+"}")
	return nil
}

// checks writes the questions of one side. The error goes between before
// and after.
// cup: allow-plain the lines of a check
func checks(units []*StepUnit, step, side, before, after string) string {
	out := ""
	for _, unit := range units {
		out += "if !" + unit.Ask + " {\n" + before + "&StepContractError{" + strconv.Quote(step) + ", " +
			strconv.Quote(side) + ", " + strconv.Quote(unit.Title) + "}" + after + "\n}\n"
	}
	return out
}
