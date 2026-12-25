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

func camel(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

func goFuncs(t *testing.T) map[string]*ast.FuncDecl {
	t.Helper()
	files, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	out := map[string]*ast.FuncDecl{}
	for _, f := range files {
		if !strings.HasSuffix(f.Name(), ".go") || strings.HasSuffix(f.Name(), "_test.go") {
			continue
		}
		file, err := parser.ParseFile(token.NewFileSet(), f.Name(), nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, d := range file.Decls {
			if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil {
				out[fn.Name.Name] = fn
			}
		}
	}
	return out
}

func paramCount(fn *ast.FuncDecl) int {
	n := 0
	for _, p := range fn.Type.Params.List {
		if len(p.Names) == 0 {
			n++
		}
		n += len(p.Names)
	}
	return n
}

func isMeasured(e ast.Expr) bool {
	id, ok := e.(*ast.Ident)
	return ok && id.Name == "Measured"
}

// Given the scope page, when API coverage is checked, then every in-scope function that Go has
// owns a U form (one Measured per plain real input, in order) and a Propagate form (slices and a matrix).
func TestCompleteUncertainAPICoverage(t *testing.T) {
	doc, err := os.ReadFile(repoPath(t, "docs/uncertainty-scope.md"))
	if err != nil {
		t.Fatal(err)
	}
	funcs := goFuncs(t)
	row := regexp.MustCompile("(?m)^\\| `([a-z0-9_]+)` \\| in scope \\|")
	// The plain Go functions exist for every function of the scope page. The Go U and Propagate forms
	// of the water viscosity, water conductivity, melting and sublimation functions are open (see CHANGELOG.md);
	// the list holds exactly those functions, so a finished form must leave the list.
	noU := map[string]bool{
		"melting_pressure": true, "sublimation_pressure": true, "water_conductivity": true,
		"water_conductivity_enhanced": true, "water_viscosity": true, "water_viscosity_enhanced": true,
	}
	noGo := map[string]bool{}
	covered := 0
	for _, m := range row.FindAllStringSubmatch(string(doc), -1) {
		name := camel(m[1])
		plain, ok := funcs[name]
		if !ok {
			if !noGo[m[1]] {
				t.Errorf("%s: in scope, no Go function and not in the list of absent functions", m[1])
			}
			continue
		}
		if noGo[m[1]] {
			t.Errorf("%s: now exists in Go; remove it from the absent list", m[1])
		}
		u, up := funcs[name+"U"], funcs[name+"Propagate"]
		if noU[m[1]] {
			if u != nil || up != nil {
				t.Errorf("%s: now has a U form; remove it from the open list", m[1])
			}
			continue
		}
		if u == nil || up == nil {
			t.Errorf("%s: missing U or Propagate form", name)
			continue
		}
		// plain inputs: terms, constants, then t; the real inputs are the last ones
		n := paramCount(plain)
		if paramCount(u) != n {
			t.Errorf("%s: U form has %d parameters, plain has %d", name, paramCount(u), n)
		}
		last := u.Type.Params.List[len(u.Type.Params.List)-1]
		if !isMeasured(last.Type) {
			t.Errorf("%s: last parameter of the U form is not Measured", name)
		}
		pl := up.Type.Params.List
		_, matrix := pl[len(pl)-1].Type.(*ast.ArrayType)
		_, slices := pl[len(pl)-2].Type.(*ast.ArrayType)
		if !matrix || !slices || len(pl[len(pl)-2].Names) != 2 {
			t.Errorf("%s: Propagate form must end with value slice, std_dev slice, matrix", name)
		}
		covered++
	}
	if covered != 8 {
		t.Fatalf("covered %d functions, want 8", covered)
	}
}

// Given docs/go.md, when read, then plain usage comes first, the uncertainty section shows both
// calls side by side, and the page says that plain calls do not change.
func TestDocsGoUncertaintySection(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := string(must(os.ReadFile("uncertain_docs_example_test.go")))
	_, rest, _ := strings.Cut(src, "// uncertain-docs:start\n")
	code, _, _ := strings.Cut(rest, "// uncertain-docs:end")
	var lines []string
	for line := range strings.SplitSeq(strings.TrimRight(code, "\t\n"), "\n") {
		lines = append(lines, strings.TrimPrefix(line, "\t"))
	}
	block := "```go\n" + strings.Join(lines, "\n") + "\n```"
	at := strings.Index(doc, block)
	if at < 0 {
		t.Fatal("docs/go.md: missing the uncertainty example block")
	}
	head := strings.Index(doc, "## Uncertainty")
	if head < 0 || head > at {
		t.Fatal("docs/go.md: the example is not in the Uncertainty section")
	}
	if strings.Contains(strings.ToLower(doc[:head]), "uncertain") {
		t.Fatal("docs/go.md: uncertainty is discussed before its section")
	}
	if !strings.Contains(doc, "Plain calls do not change") {
		t.Fatal("docs/go.md: missing the sentence that plain calls do not change")
	}
}
