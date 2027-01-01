# Excel XLL

The XLL registers `HELMHOLTZ` worksheet functions over the native C library.
See [the XLL guide](../docs/excel-xll.md) for installation, inputs and examples.

## version

`=HELMHOLTZ.VERSION()` returns the version text of the linked C library in a
single cell. It takes no arguments and has no units or error-detail argument.
The text uses storage owned by the XLL. The native harness checks the returned
Excel string against `rm_helmholtz_version()` on repeated calls.
