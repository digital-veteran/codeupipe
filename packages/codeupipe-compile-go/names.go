// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"strconv"
	"strings"
	"unicode"
)

// cup: allow-plain a name for a label
func numbered(base string, count int) string {
	if count > 1 {
		return base + "#" + strconv.Itoa(count)
	}
	return base
}

// cup: allow-plain a name for a function of the module
func twoDigits(n int) string {
	if n < 10 {
		return "0" + strconv.Itoa(n)
	}
	return strconv.Itoa(n)
}

// exported gives the field name of a key: "user_email" gives UserEmail.
// cup: allow-plain a name for a field of the module
func exported(key string) string {
	var name strings.Builder
	upper := true
	for _, c := range key {
		if !unicode.IsLetter(c) && !unicode.IsDigit(c) {
			upper = true
			continue
		}
		if upper {
			c = unicode.ToUpper(c)
			upper = false
		}
		name.WriteRune(c)
	}
	made := name.String()
	if made == "" || !unicode.IsUpper([]rune(made)[0]) {
		return "K" + made
	}
	return made
}
