package helmholtz

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

// Given the C header, when each function name (without the _f32 form) is looked up in the Go
// sources, then it is a Go function of the camel-case name or is listed with the Go name that holds it.
func TestEveryCFunctionIsInGo(t *testing.T) {
	header, err := os.ReadFile(repoPath(t, "capi/include/ricemath_helmholtz.h"))
	if err != nil {
		t.Fatal(err)
	}
	// The C function is offered under another Go name (a constructor, a type or a constant).
	other := map[string]string{
		"critical_point": "NewCriticalPoint", "mixture_alpha": "MixtureAlphaOf", "saturation_p": "NewSaturationP",
		"saturation_slopes": "NewSaturationSlopes", "state": "State", "state_derived": "NewStateDerived",
		"vaporization": "NewVaporization", "version": "Version",
		// Go reports errors as error values with errors.Is categories; there is no integer code to name.
		"error_kind": "ErrInvalidInput", "error_kind_name": "ErrInvalidInput",
	}
	declared := map[string]bool{}
	files, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range files {
		if !strings.HasSuffix(f.Name(), ".go") || strings.HasSuffix(f.Name(), "_test.go") {
			continue
		}
		file, perr := parser.ParseFile(token.NewFileSet(), f.Name(), nil, 0)
		if perr != nil {
			t.Fatal(perr)
		}
		for _, d := range file.Decls {
			switch d := d.(type) {
			case *ast.FuncDecl:
				if d.Recv == nil {
					declared[d.Name.Name] = true
				}
			case *ast.GenDecl:
				for _, sp := range d.Specs {
					switch sp := sp.(type) {
					case *ast.TypeSpec:
						declared[sp.Name.Name] = true
					case *ast.ValueSpec:
						for _, n := range sp.Names {
							declared[n.Name] = true
						}
					}
				}
			}
		}
	}
	names := regexp.MustCompile(`(?m)\brm_helmholtz_([a-z0-9_]+)\(`).FindAllStringSubmatch(string(header), -1)
	if len(names) < 40 {
		t.Fatalf("read only %d functions from the header", len(names))
	}
	for _, m := range names {
		n := m[1]
		if strings.HasSuffix(n, "_f32") {
			continue
		}
		want := camel(n)
		if o, ok := other[n]; ok {
			want = o
		}
		if !declared[want] {
			t.Errorf("C function %s: no Go declaration %s", n, want)
		}
	}
}
