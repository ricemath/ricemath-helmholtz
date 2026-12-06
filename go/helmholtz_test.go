package helmholtz

import (
	"errors"
	"fmt"
	"io"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-helmholtz-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err  error
		text string
	}{
		{&InvalidInputError{Name: "t", Reason: "r"}, "invalid input t: r"},
		{&NoValueError{Reason: "r"}, "no value: r"},
		{&NoConvergenceError{Reason: "r"}, "no convergence: r"},
	}
	for index, tc := range cases {
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %s", tc.err)
		}
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		for targetIndex, target := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence, errors.New("other")} {
			if errors.Is(wrapped, target) != (targetIndex == index) {
				t.Fatalf("Is(%v, %v)", wrapped, target)
			}
		}
	}
	var invalid *InvalidInputError
	var noValue *NoValueError
	var noConvergence *NoConvergenceError
	if !errors.As(fmt.Errorf("wrapped: %w", cases[0].err), &invalid) || invalid.Name != "t" || invalid.Reason != "r" {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", cases[1].err), &noValue) || noValue.Reason != "r" {
		t.Fatal("NoValueError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", cases[2].err), &noConvergence) || noConvergence.Reason != "r" {
		t.Fatal("NoConvergenceError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for name, count := range map[string]int{"cases.tsv": 43, "values.tsv": 3390, "values_f32.tsv": 3295} {
		path := filepath.Join("..", "tests", "fixtures", name)
		table, err := fixture.Read(path)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count {
			t.Fatalf("%s: %d rows, want %d", name, len(table.Rows), count)
		}
		f, err := os.OpenInRoot(filepath.Dir(path), filepath.Base(path))
		if err != nil {
			t.Fatal(err)
		}
		data, err := io.ReadAll(f)
		if closeErr := f.Close(); closeErr != nil {
			t.Fatal(closeErr)
		}
		if err != nil {
			t.Fatal(err)
		}
		for line := range strings.SplitSeq(string(data), "\n") {
			if strings.HasPrefix(line, "#") {
				continue
			}
			if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
				t.Fatalf("%s: header differs", name)
			}
			break
		}
		for i, column := range table.Columns {
			if table.Col(column) != i {
				t.Fatalf("column %s", column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# only comment\n", ""} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", data)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("accepted missing file")
	}
	data := "# comment\r\na\tb\r\n# between rows\r\n1\t\r\n"
	if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
		t.Fatalf("rows: %v", table.Rows)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted invalid number")
			}
		default:
			if !ok || err != nil {
				t.Fatalf("%s: %v", field, err)
			}
			if field == "nan" && !math.IsNaN(v) || field == "inf" && !math.IsInf(v, 1) || field == "-inf" && !math.IsInf(v, -1) || field == "1.25" && v != 1.25 {
				t.Fatalf("%s: %v", field, v)
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	for _, sep := range []string{",", ";"} {
		got, err := fixture.Floats("1"+sep+"2", sep)
		if err != nil || !reflect.DeepEqual(got, []float64{1, 2}) {
			t.Fatalf("list: %v, %v", got, err)
		}
	}
	if got, err := fixture.Floats("-", ","); err != nil || len(got) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
