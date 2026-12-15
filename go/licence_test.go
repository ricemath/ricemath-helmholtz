package helmholtz

import (
	"bytes"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// readLicence reads only the three fixed licence paths in the module folder.
func readLicence(t *testing.T, name string) []byte {
	t.Helper()
	var b []byte
	var err error
	switch name {
	case "LICENSE-MIT":
		b, err = os.ReadFile("LICENSE-MIT")
	case "LICENSE-APACHE":
		b, err = os.ReadFile("LICENSE-APACHE")
	case "NOTICE":
		b, err = os.ReadFile("NOTICE")
	default:
		t.Fatalf("unknown licence file: %s", name)
	}
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	return b
}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		b := readLicence(t, name)
		if len(b) == 0 {
			t.Fatalf("%s is empty", name)
		}
	}
}

// TestLicenceFilesMatchRoot checks that each copy equals the root file.
func TestLicenceFilesMatchRoot(t *testing.T) {
	for _, name := range licenceNames {
		got := readLicence(t, name)
		if !bytes.Equal(got, repoFile(t, name)) {
			t.Errorf("%s differs from the root file", name)
		}
	}
}
