// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipe

import (
	"context"
	"reflect"
	"strconv"
)

// requirer is a step that says what it needs.
type requirer[P any] interface {
	Requires() []PredicateOf[P]
}

// ensurer is a step that says what it promises.
type ensurer[P any] interface {
	Ensures() []PredicateOf[P]
}

// condition is one Predicate of a step contract, with its name in an error.
type condition[P any] struct {
	name      string
	predicate PredicateOf[P]
}

// stepContract is the two sides of one step contract, read once. It is nil
// for a step with no condition, so that a run asks only that.
type stepContract[P any] struct {
	requires []condition[P]
	ensures  []condition[P]
}

// contractOf reads the step contract of a Filter, a Tap or a named pipeline.
//
// It panics for a method that a run would not see. Go says nothing about a
// Requires with another result, or one that only the pointer to the step has.
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
func contractOf[P any](step any, isTap bool) *stepContract[P] {
	contract := &stepContract[P]{}
	if given, ok := step.(requirer[P]); ok {
		contract.requires = conditionsOf(step, "Requires", given.Requires())
	} else {
		refuseHidden(step, "Requires")
	}
	given, ok := step.(ensurer[P])
	switch {
	case ok && isTap:
		panic("codeupipe: " + labelOf(step) + " is a Tap, and a Tap has no Ensures: it does not write")
	case ok:
		contract.ensures = conditionsOf(step, "Ensures", given.Ensures())
	default:
		refuseHidden(step, "Ensures")
	}
	if len(contract.requires) == 0 && len(contract.ensures) == 0 {
		return nil
	}
	return contract
}

// refuseHidden panics when step has the method and a run would not see it.
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
func refuseHidden(step any, method string) {
	t := reflect.TypeOf(step)
	found := false
	pointer := false
	// The names are constants, so that the linker still drops the methods
	// that a program does not use.
	if method == "Requires" {
		_, found = t.MethodByName("Requires")
		_, pointer = reflect.PointerTo(t).MethodByName("Requires")
	} else {
		_, found = t.MethodByName("Ensures")
		_, pointer = reflect.PointerTo(t).MethodByName("Ensures")
	}
	label := labelOf(step)
	if found {
		panic("codeupipe: " + label + "." + method + " is not a step contract. Write it as " +
			"`" + method + "() []codeupipe.Predicate`, for the data that the pipeline carries")
	}
	if pointer {
		panic("codeupipe: " + label + "." + method + " has a pointer receiver, and the step is not a pointer. " +
			"Add &" + label + "{}, or give the method a value receiver")
	}
}

// conditionsOf names the conditions of one side. The second of a type is
// "AtLeastPredicate#2".
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
func conditionsOf[P any](step any, method string, given []PredicateOf[P]) []condition[P] {
	uses := map[string]int{}
	conditions := make([]condition[P], len(given))
	for i, predicate := range given {
		if predicate == nil {
			panic("codeupipe: " + labelOf(step) + "." + method + " gives a nil Predicate")
		}
		conditions[i] = condition[P]{nameOf(predicate, uses), predicate}
	}
	return conditions
}

// nameOf gives the name of a condition in an error.
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
func nameOf(predicate any, uses map[string]int) string {
	switch key := predicate.(type) {
	case KeyPredicate:
		return key.String()
	case *KeyPredicate:
		return key.String()
	}
	name := labelOf(predicate)
	uses[name]++
	if count := uses[name]; count > 1 {
		return name + "#" + strconv.Itoa(count)
	}
	return name
}

// check asks the conditions in order. The first that is false is the error.
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
func check[P any](ctx context.Context, conditions []condition[P], step, side string, payload P) error {
	for i := range conditions {
		if !conditions[i].predicate.Test(ctx, payload) {
			return &StepContractError{Step: step, Side: side, Condition: conditions[i].name}
		}
	}
	return nil
}
