I will inspect the C ABI and existing Perl distribution, then write failing binding tests.
I will implement table-driven FFI calls and structured errors within the authorized files.
Missing C exports will use the explicit exception; the full gate will verify the result.
The existing C API lacks 17 required exports; I will use the explicit C-export exception and preserve existing ABI order.
