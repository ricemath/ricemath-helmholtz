package helmholtz

import (
	"os"
	"regexp"
	"sort"
	"testing"
)

// notPortable lists the functions of the C header that Go does not give an uncertainty form for,
// each with its reason. "Not written yet" is not a reason. The list is empty: every function of the
// header has a native Go form.
var notPortable = map[string]string{}

// headerUncertainFunctions reads the C header and returns the plain names (f32 forms counted with
// their f64 form) that have a _u or _propagate form.
func headerUncertainFunctions(t *testing.T) []string {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, "capi/include/ricemath_helmholtz_uncertain.h"))
	if err != nil {
		t.Fatal(err)
	}
	re := regexp.MustCompile(`rm_helmholtz_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\(`)
	seen := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		seen[m[1]] = true
	}
	names := make([]string, 0, len(seen))
	for n := range seen {
		names = append(names, n)
	}
	sort.Strings(names)
	return names
}

// Given the C header, when its uncertainty functions are listed, then each has an exported U and
// Propagate form in go/, or is in the reasoned list notPortable. Removing one Go form fails this test.
func TestHeaderUncertaintyCoverage(t *testing.T) {
	funcs := goFuncs(t)
	names := headerUncertainFunctions(t)
	if len(names) < 14 {
		t.Fatalf("header lists %d functions, want at least 14: %v", len(names), names)
	}
	for _, n := range names {
		if reason, ok := notPortable[n]; ok {
			if reason == "" || reason == "not written yet" {
				t.Errorf("%s: the reason is not valid", n)
			}
			continue
		}
		for _, suffix := range []string{"U", "Propagate"} {
			if funcs[camel(n)+suffix] == nil {
				t.Errorf("%s: header has an uncertainty form, go/ has no %s%s", n, camel(n), suffix)
			}
		}
	}
	for n := range notPortable {
		if funcs[camel(n)+"U"] != nil {
			t.Errorf("%s: now has a Go form; remove it from notPortable", n)
		}
	}
}
