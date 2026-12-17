Plan: port to go/ what the x57 doc lists as built. It lists no new function; only surface tension, already present.
Check: go/ancillary.go has SurfaceTension and SurfaceTensionDt, replayed in go/ancillary_test.go.
Next: add one line for Go to the x57 doc, then run tools/gate.sh.
