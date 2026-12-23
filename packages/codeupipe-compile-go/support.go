// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

// support is the part of each module that does not depend on the steps.
// DATA is the name of its struct.
const support = `// Opt is the value of a key, which a Payload can lack.
type Opt[T any] struct {
	Value T
	Set   bool
}

// Some is a key that is present.
func Some[T any](value T) Opt[T] { return Opt[T]{Value: value, Set: true} }

// Any gives the value, or nil when the key is absent, as Payload.Get does.
func (o Opt[T]) Any() any {
	if !o.Set {
		return nil
	}
	return o.Value
}

// StepFailure is a Tap error that State keeps.
type StepFailure struct {
	Label string
	Err   error
}

// State records one run of RunObserved. A run empties it first.
type State struct {
	Executed []string
	Skipped  []string
	Errors   []StepFailure
	Timing   bool // set to true to have Timings
	Timings  map[string]time.Duration
	TraceID  string // the caller's, to follow a run
}

// Observer sees the lifecycle of a run, as a Hook does. step is "" for the
// pipeline itself.
type Observer interface {
	Before(ctx context.Context, step string, data *DATA)
	After(ctx context.Context, step string, data *DATA)
	OnError(ctx context.Context, step string, err error, data *DATA)
}

type cupWatch struct {
	ctx       context.Context
	state     *State
	observers []Observer
	data      *DATA
}

func cupStart(ctx context.Context, state *State, observers []Observer, data *DATA) cupWatch {
	if state == nil {
		state = &State{}
	}
	state.Executed, state.Skipped, state.Errors, state.Timings = nil, nil, nil, nil
	for _, observer := range observers {
		observer.Before(ctx, "", data)
	}
	return cupWatch{ctx, state, observers, data}
}

func (w cupWatch) end() {
	for _, observer := range w.observers {
		observer.After(w.ctx, "", w.data)
	}
}

func (w cupWatch) tap(label string, err error) {
	if err != nil {
		w.state.Errors = append(w.state.Errors, StepFailure{label, err})
	}
	w.state.Executed = append(w.state.Executed, label)
}

func (w cupWatch) timed(label string, started time.Time) {
	if !w.state.Timing {
		return
	}
	if w.state.Timings == nil {
		w.state.Timings = map[string]time.Duration{}
	}
	w.state.Timings[label] = time.Since(started)
}

func (w cupWatch) step(label string, run func() (bool, error)) error {
	var started time.Time
	if w.state.Timing {
		started = time.Now()
	}
	for _, observer := range w.observers {
		observer.Before(w.ctx, label, w.data)
	}
	ran, err := run()
	if err != nil {
		w.timed(label, started)
		for _, observer := range w.observers {
			observer.OnError(w.ctx, label, err, w.data)
		}
		for _, observer := range w.observers {
			observer.OnError(w.ctx, "", err, w.data)
		}
		return err
	}
	if ran {
		w.state.Executed = append(w.state.Executed, label)
	} else {
		w.state.Skipped = append(w.state.Skipped, label)
	}
	for _, observer := range w.observers {
		observer.After(w.ctx, label, w.data)
	}
	w.timed(label, started)
	return nil
}

// cupNumber gives a number of any Go type as a float64, as a Payload does.
func cupNumber(value any) any {
	switch n := value.(type) {
	case int:
		return float64(n)
	case int8:
		return float64(n)
	case int16:
		return float64(n)
	case int32:
		return float64(n)
	case int64:
		return float64(n)
	case uint:
		return float64(n)
	case uint8:
		return float64(n)
	case uint16:
		return float64(n)
	case uint32:
		return float64(n)
	case uint64:
		return float64(n)
	case uintptr:
		return float64(n)
	case float32:
		return float64(n)
	}
	return value
}

`
