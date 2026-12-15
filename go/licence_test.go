package helmholtz

import (
	"bytes"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		b, err := os.ReadFile(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if len(b) == 0 {
			t.Fatalf("%s is empty", name)
		}
	}
}

// TestLicenceFilesMatchRoot checks that each copy equals the root file.
func TestLicenceFilesMatchRoot(t *testing.T) {
	for _, name := range licenceNames {
		got, err := os.ReadFile(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !bytes.Equal(got, repoFile(t, name)) {
			t.Errorf("%s differs from the root file", name)
		}
	}
}
