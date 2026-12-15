package helmholtz

// Version is the library version shared with the Rust crate.
const Version = "0.1.2"

// Float accepts both floating-point precisions and their named types.
type Float interface{ ~float32 | ~float64 }
