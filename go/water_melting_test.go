package helmholtz

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Given the rows melting_range of tests/data/water_melting.tsv, when MeltingRange runs for f64 and f32,
// then Lo and Hi equal the reference (tolerance 0 as in the Rust test).
func TestMeltingRangeMatchesReference(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/water_melting.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	forms := map[string]IceForm{"Ih": IceIh, "III": IceIII, "V": IceV, "VI": IceVI, "VII": IceVII}
	rows := 0
	for line := range strings.SplitSeq(string(data), "\n") {
		f := strings.Split(line, "\t")
		if len(f) < 5 || f[0] != "melting_range" {
			continue
		}
		want, perr := strconv.ParseFloat(f[4], 64)
		if perr != nil {
			t.Fatal(perr)
		}
		r, merr := MeltingRange[float64](forms[f[1]])
		r32, merr32 := MeltingRange[float32](forms[f[1]])
		if merr != nil || merr32 != nil {
			t.Fatal(merr, merr32)
		}
		got, got32 := r.Lo, float32(0)
		got32 = r32.Lo
		if f[2] == "1" {
			got, got32 = r.Hi, r32.Hi
		}
		if got != want || got32 != float32(want) {
			t.Errorf("%s %s: got %v / %v, want %v", f[1], f[2], got, got32, want)
		}
		rows++
	}
	if rows != 10 {
		t.Fatalf("rows %d, want 10", rows)
	}
}

// Given an ice value outside the five forms, when MeltingRange runs, then it returns an invalid-input error.
func TestMeltingRangeInvalidIce(t *testing.T) {
	for _, ice := range []IceForm{-1, 5, math.MaxInt32} {
		if _, err := MeltingRange[float64](ice); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("ice %d: err %v", ice, err)
		}
	}
}
