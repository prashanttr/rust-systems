# seqlist-ffi

C bindings for `seqlist::Queue<i64>`, built as both a shared library
(`.so` / `.dylib`) and a static library (`.a`). Use it to call the queue from
C, C++, or Python (`ctypes`).

All FFI `unsafe` code lives in this crate, so the main `seqlist` crate keeps
`#![deny(unsafe_code)]`.

## Layout

| File | Purpose |
|---|---|
| `Cargo.toml` | `crate-type = ["cdylib", "staticlib"]` |
| `src/lib.rs` | `extern "C"` functions wrapping `Queue<i64>` |
| `seqlist.h` | C header for those functions (written by hand) |
| `main.c` | Small C program that uses the library |

## C API

```c
SeqQueue *seq_queue_new(void);
void      seq_queue_free(SeqQueue *q);
void      seq_queue_push_back(SeqQueue *q, int64_t value);
bool      seq_queue_pop_front(SeqQueue *q, int64_t *out);
size_t    seq_queue_len(const SeqQueue *q);
```

- `SeqQueue` is an opaque handle: C only holds a pointer to it.
- Every queue from `seq_queue_new` must be freed exactly once with
  `seq_queue_free`. Passing null to `seq_queue_free` is allowed.
- `seq_queue_pop_front` returns `false` when the queue is empty and leaves
  `*out` unchanged.
- The queue is not thread-safe: don't use one queue from several threads at
  once.

## Build

From the workspace root:

```bash
cargo build --release -p seqlist-ffi
```

Outputs in `target/release/`:

- `libseqlist_ffi.so` on Linux, `libseqlist_ffi.dylib` on macOS
- `libseqlist_ffi.a`

## Link from C

Run these from this directory.

**Dynamic:**

```bash
gcc main.c -I. -L../target/release -lseqlist_ffi -o main_dyn
LD_LIBRARY_PATH=../target/release ./main_dyn      # Linux
DYLD_LIBRARY_PATH=../target/release ./main_dyn    # macOS
```

**Static:** the `.a` includes the Rust standard library, but you still need to
link the system libraries it uses. Ask Cargo for the list on your platform:

```bash
cargo rustc --release -p seqlist-ffi --crate-type staticlib -- --print native-static-libs
gcc main.c -I. ../target/release/libseqlist_ffi.a <libs printed above> -o main_static
```

On Linux the list was `-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`.

To shrink the static binary, add to the workspace `Cargo.toml`:

```toml
[profile.release]
strip = true
lto = true
```

## Call from Python

```python
import ctypes

lib = ctypes.CDLL("../target/release/libseqlist_ffi.so")  # .dylib on macOS
lib.seq_queue_new.restype = ctypes.c_void_p
lib.seq_queue_push_back.argtypes = [ctypes.c_void_p, ctypes.c_int64]
lib.seq_queue_pop_front.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_int64)]
lib.seq_queue_pop_front.restype = ctypes.c_bool
lib.seq_queue_free.argtypes = [ctypes.c_void_p]

q = lib.seq_queue_new()
lib.seq_queue_push_back(q, 7)
out = ctypes.c_int64()
while lib.seq_queue_pop_front(q, ctypes.byref(out)):
    print(out.value)
lib.seq_queue_free(q)
```

For real Python extensions, PyO3 + maturin is a better fit than `ctypes`.

## Notes

- `#[unsafe(no_mangle)] pub extern "C"` keeps each symbol name as written and
  uses the C calling convention.
- Functions that take pointers are `unsafe fn` with a `# Safety` doc section
  describing what the caller must guarantee.
- A panic inside an `extern "C"` function aborts the process instead of
  unwinding into C.
- `cbindgen` can generate `seqlist.h` from `src/lib.rs` so the two don't drift
  apart.
