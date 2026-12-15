package helmholtz

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// Given the document, when compared with marked examples, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	if err := docsExampleMismatch(doc, source); err != nil {
		t.Fatal(err)
	}
	// Given an altered output line, when checked, then its exact document line is reported.
	marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
	before, output, _ := strings.Cut(doc, marker)
	block, _, _ := strings.Cut(output, "\n```")
	for i, line := range strings.Split(block, "\n") {
		t.Run(fmt.Sprintf("output_line_%d", i+1), func(t *testing.T) {
			changed := strings.Replace(doc, "\n"+line+"\n", "\nchanged "+line+"\n", 1)
			want := fmt.Sprintf("docs/go.md:%d: got %q, want %q",
				strings.Count(before+marker, "\n")+i+1, "changed "+line, line)
			if err := docsExampleMismatch(changed, source); err == nil || err.Error() != want {
				t.Fatalf("output-line diagnostic: got %v, want %s", err, want)
			}
		})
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
	doc := string(repoFile(t, "docs/go.md"))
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

// Given the module page, when read, then its existing headings stay in order.
func TestDocsModuleReadmeSections(t *testing.T) {
	doc := moduleDoc(t, "README.md")
	previous := -1
	for _, heading := range []string{"# helmholtz, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"} {
		position := strings.Index(doc, heading+"\n")
		if position <= previous {
			t.Errorf("README.md: missing or misplaced heading %q", heading)
		}
		previous = position
	}
	for _, required := range []string{
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/helmholtz.svg)](https://pkg.go.dev/ricemath.com/helmholtz)",
		"go get ricemath.com/helmholtz@latest", "go/vX.Y.Z", "CHANGELOG.md",
		"MIT OR Apache-2.0", "LICENSE-MIT", "LICENSE-APACHE",
		"https://github.com/ricemath/ricemath-helmholtz/blob/HEAD/docs/go.md",
	} {
		if !strings.Contains(doc, required) {
			t.Errorf("README.md: missing %q", required)
		}
	}
}

func moduleDoc(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given the first marked example, when compared, then the program and output agree.
func TestDocsModuleReadmeExample(t *testing.T) {
	doc, source := moduleDoc(t, "README.md"), moduleDoc(t, "example_test.go")
	if err := moduleExampleMismatch(doc, source); err != nil {
		t.Fatal(err)
	}
}

// Given changed output, when compared, then the error names its document line.
func TestDocsModuleReadmeChangedOutput(t *testing.T) {
	doc, source := moduleDoc(t, "README.md"), moduleDoc(t, "example_test.go")
	before, after, ok := strings.Cut(doc, "```text\n")
	if !ok {
		t.Fatal("README.md: missing output")
	}
	output, rest, _ := strings.Cut(after, "\n```")
	for i, line := range strings.Split(output, "\n") {
		lines := strings.Split(output, "\n")
		lines[i] = "changed " + line
		changed := before + "```text\n" + strings.Join(lines, "\n") + "\n```" + rest
		want := fmt.Sprintf("README.md:%d: got %q, want %q", strings.Count(before+"```text\n", "\n")+i+1, lines[i], line)
		if err := moduleExampleMismatch(changed, source); err == nil || err.Error() != want {
			t.Fatalf("got %v, want %s", err, want)
		}
	}
	for _, changed := range []string{
		strings.Replace(doc, output+"\n```", "\n```", 1),
		strings.Replace(doc, output+"\n```", output+"\nextra\n```", 1),
		strings.Replace(doc, "AncillaryPressure(terms,", "AncillaryPressure(nil,", 1),
	} {
		if err := moduleExampleMismatch(changed, source); err == nil {
			t.Error("altered example was accepted")
		}
	}
}

func moduleExampleMismatch(doc, source string) error {
	_, marked, _ := strings.Cut(source, "// docs:start\n")
	code, rest, ok := strings.Cut(marked, "// docs:end")
	if !ok {
		return fmt.Errorf("example_test.go: missing marked example")
	}
	_, program, _ := strings.Cut(doc, "```go\npackage main\n")
	_, body, _ := strings.Cut(program, "func main() {\n")
	body, _, _ = strings.Cut(body, "\n}\n```")
	if strings.TrimSpace(body) != strings.TrimSpace(code) {
		return fmt.Errorf("README.md: program differs from first marked example")
	}
	_, output, _ := strings.Cut(rest, "// Output:\n")
	var expected []string
	for line := range strings.SplitSeq(output, "\n") {
		value, comment := strings.CutPrefix(strings.TrimSpace(line), "// ")
		if !comment {
			break
		}
		expected = append(expected, value)
	}
	before, after, ok := strings.Cut(doc, "```text\n")
	got, _, closed := strings.Cut(after, "\n```")
	if !ok || !closed {
		return fmt.Errorf("README.md: missing or unclosed output block")
	}
	lines := strings.Split(got, "\n")
	for i := 0; i < max(len(lines), len(expected)); i++ {
		actual, want := "<missing>", "<missing>"
		if i < len(lines) {
			actual = lines[i]
		}
		if i < len(expected) {
			want = expected[i]
		}
		if actual != want {
			return fmt.Errorf("README.md:%d: got %q, want %q", strings.Count(before+"```text\n", "\n")+i+1, actual, want)
		}
	}
	return nil
}

// Given module documents, when links are checked, then local targets exist in the module.
func TestDocsModuleLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		doc := moduleDoc(t, name)
		doc = regexp.MustCompile("(?s)```.*?```").ReplaceAllString(doc, "")
		doc = regexp.MustCompile("`[^`\\n]*`").ReplaceAllString(doc, "")
		for _, match := range regexp.MustCompile(`\]\(([^)]+)\)`).FindAllStringSubmatch(doc, -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			path, _, _ := strings.Cut(target, "#")
			if path == "" {
				path = name
			}
			if !filepath.IsLocal(path) {
				t.Errorf("%s: link leaves module: %s", name, target)
				continue
			}
			if _, err := os.Stat(path); err != nil {
				t.Errorf("%s: broken link %s: %v", name, target, err)
			}
		}
	}
}

// Given release notes, when read, then the first release matches the library version.
func TestDocsModuleChangelog(t *testing.T) {
	doc := moduleDoc(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^]]+)\]`).FindStringSubmatch(doc)
	if len(match) != 2 || match[1] != Version {
		t.Fatalf("CHANGELOG.md: first release must be %s, got %v", Version, match)
	}
	if !strings.Contains(doc, "go/v"+Version) || !strings.Contains(doc, "First Go release") {
		t.Fatal("CHANGELOG.md: missing release tag or first-release description")
	}
}

// Given module files, when scanned, then obsolete installation instructions are absent.
func TestDocsModuleNoObsoleteInstall(t *testing.T) {
	obsolete := regexp.MustCompile(`(?m)replace\s+` + regexp.QuoteMeta("ricemath.com/helmholtz"))
	oldPath := "github.com/ricemath/" + "ricemath-helmholtz-rust/go"
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		data, err := fs.ReadFile(os.DirFS("."), filepath.ToSlash(path))
		if err != nil {
			return err
		}
		if obsolete.Match(data) || strings.Contains(string(data), oldPath) {
			t.Errorf("%s: obsolete module install text", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

// Given package sources, when parsed, then doc.go alone supplies the package comment.
func TestDocsModulePackageComment(t *testing.T) {
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range files {
		file, parseErr := parser.ParseFile(token.NewFileSet(), name, nil, parser.ParseComments)
		if parseErr != nil {
			t.Fatal(parseErr)
		}
		if name != "doc.go" && file.Doc != nil {
			t.Errorf("%s: package comment belongs in doc.go", name)
		}
	}
	file, err := parser.ParseFile(token.NewFileSet(), "doc.go", nil, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	if len(file.Decls) != 0 || file.Doc == nil {
		t.Fatal("doc.go must contain only the package clause and its comment")
	}
	for _, text := range []string{"Package helmholtz", "standard library", "~float32 | ~float64", "[ErrInvalidInput]", "# Examples"} {
		if !strings.Contains(file.Doc.Text(), text) {
			t.Errorf("doc.go: missing %q", text)
		}
	}
}
