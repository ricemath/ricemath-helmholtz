package helmholtz

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"strings"
	"testing"
)

// Given the document, when compared with marked examples, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(must(os.ReadFile("../docs/go.md")))
	source := string(must(os.ReadFile("example_test.go")))
	if err := docsExampleMismatch(doc, source); err != nil {
		t.Fatal(err)
	}
	// Given an altered pressure output, when checked, then the diagnostic names its line.
	marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
	start := strings.Index(doc, marker) + len(marker)
	changed := doc[:start] + "changed " + doc[start:]
	if err := docsExampleMismatch(changed, source); err == nil || !strings.Contains(err.Error(), "docs/go.md:") || !strings.Contains(err.Error(), "changed ") {
		t.Fatalf("missing output-line diagnostic: %v", err)
	}
}

func docsExampleMismatch(doc, source string) error {
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		return fmt.Errorf("want two marked examples, got %d", len(parts)-1)
	}
	var outputs []string
	for _, part := range parts[1:] {
		code, rest, ok := strings.Cut(part, "// docs:end")
		if !ok {
			return fmt.Errorf("missing docs:end")
		}
		var lines []string
		for line := range strings.SplitSeq(strings.TrimRight(code, "\t\n"), "\n") {
			lines = append(lines, strings.TrimPrefix(line, "\t"))
		}
		if !strings.Contains(doc, "```go\n"+strings.Join(lines, "\n")+"\n```") {
			return fmt.Errorf("docs/go.md: missing marked Go block starting %q", lines[0])
		}
		_, output, ok := strings.Cut(rest, "// Output:\n")
		if !ok {
			return fmt.Errorf("missing Output comment")
		}
		for line := range strings.SplitSeq(output, "\n") {
			text, comment := strings.CutPrefix(strings.TrimPrefix(line, "\t"), "// ")
			if !comment {
				break
			}
			outputs = append(outputs, text)
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output block")
	}
	block, _, closed := strings.Cut(after, "\n```")
	if !closed {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	got := strings.Split(block, "\n")
	for i := 0; i < max(len(got), len(outputs)); i++ {
		actual, expected := "<missing>", "<missing>"
		if i < len(got) {
			actual = got[i]
		}
		if i < len(outputs) {
			expected = outputs[i]
		}
		if actual != expected {
			line := strings.Count(before+marker, "\n") + i + 1
			return fmt.Errorf("docs/go.md:%d: got %q, want %q", line, actual, expected)
		}
	}
	return nil
}

// Given the existing port map, when reading the API table, then all 37 functions are named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(must(os.ReadFile("../docs/go.md")))
	file := must(parser.ParseFile(token.NewFileSet(), "virial_test.go", nil, 0))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			index, ok := entry.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := index.X.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 37 {
		t.Fatalf("port map: got %d functions, want 37", count)
	}
}
