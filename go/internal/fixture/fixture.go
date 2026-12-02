// Package fixture reads the shared, generated tab-separated reference tables.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table holds the column names and unconverted row fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comments and rejects missing headers or inconsistent row widths.
func Read(path string) (*Table, error) {
	f, err := os.Open(path) //nolint:gosec // Callers intentionally select the local fixture file to read.
	if err != nil {
		return nil, fmt.Errorf("open fixture: %w", err)
	}
	defer func() { _ = f.Close() }()
	table := new(Table)
	scanner := bufio.NewScanner(f)
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			if text == "" {
				return nil, fmt.Errorf("fixture %s:%d: empty header", path, line)
			}
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s:%d: got %d fields, want %d", path, line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: missing header", path)
	}
	return table, nil
}

// Col returns the column index, or -1 when the name is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture number %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, 0, len(fields))
	for _, item := range fields {
		v, ok, err := Float(item)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list %q: missing element", field)
		}
		values = append(values, v)
	}
	return values, nil
}
