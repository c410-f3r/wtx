# Internal Development

Intended for the development of `WTX` although some tips might be useful for your projects.

## Size constraints

A large enum aggressively used in several places can cause a negative runtime impact. In fact, this is so common that the community created several lints to prevent such a scenario.

- [large_enum_variant](https://rust-lang.github.io/rust-clippy/master/?groups=perf#large_enum_variant)
- [result_large_err](https://rust-lang.github.io/rust-clippy/master/?groups=perf#result_large_err)
- [variant_size_differences](https://doc.rust-lang.org/nightly/nightly-rustc/rustc_lint/types/static.VARIANT_SIZE_DIFFERENCES.html)

Some real-world use-cases and associated benchmarks.

* <https://ziglang.org/download/0.8.0/release-notes.html#Reworked-Memory-Layout>
* <https://github.com/rust-lang/rust/pull/100441>
* <https://github.com/rust-lang/rust/pull/95715>

That is why `WTX` has an enforced `Error` enum size of 16 bytes and that is also the reason why `WTX` has so many bare error variants.

## Performance

Many things that generally improve performance are used in the project, to name a few:

1. **Manual Vectorization**: When an algorithm is known for processing large amounts of data, several experiments are performed to analyze the best way to split loops in order to allow the compiler to take advantage of SIMD instructions.
2. **Memory Allocation**: Whenever possible, all structures related to heap allocations are only created at the instantiation level. 
3. **Fewer Dependencies**: No third-party is injected by default. In other words, additional dependencies are up to the user through the selection of Cargo features, which decreases the compilation time of full builds. For example, you can see the mere 5 dependencies required by the PostgreSQL client using `cargo tree -e normal --features _hack,crypto-alr,postgres`.
4. **Vectored and Buffered IO**: Instead of writing a single chunk of data and waiting for it to be sent, multiple chunks are gathered and transmitted in a single operation whenever possible.

## Connection Management

All protocols are expected to end a connection with a signal that allows a graceful stop. For example, when WebSocket sends a Close frame.

It is important to note that in a abrupt termination the connection ends without any type of signal and the state becomes `ClosedAbruptly`.

### Sequential code

**Local termination:** Halts further data writes by sending a local termination signal, moving the state from `Open` to `WriteClosed`. When the remote actor replies within the expected timeout, the local side echoes the signal and transitions to `ClosedGracefully`.

**Remote termination:** Halts further data reads upon receiving a remote termination signal. The system immediately replies with its own termination signal, jumping the state from `Open` to `ClosedGracefully` in one step.

### Concurrent code

**Local termination:** Halts further data writes by sending a local termination signal, moving the state from `Open` to `WriteClosed` while awaiting a remote reply. The reader observes this state and transitions to `ClosedGracefully` once the remote signal arrives or the close timeout expires.

**Remote termination:** Halts further data reads upon receiving a remote termination signal, moving the internal state from `Open` to `ReadClosed`. In a subsequent step the writer sends the termination reply and transitions the state to `ClosedGracefully`.

### Protocols

Methods associated to external reads return optional elements to reflect that a connection can be closed anytime locally or by the peer. However, there are 2 exceptions to this rule.

* `Handshakes`: Graceful stops are not expected in initial handshakes.
* `PostgreSQL`: Clients expect that a connection will never be closed by the database. It is a hard error if such a thing happens.

## Profiling

Uses the `h2load` benchmarking tool (<https://nghttp2.org/documentation/h2load-howto.htm>l) and the `h2load` internal binary (<https://github.com/c410-f3r/wtx/blob/main/wtx-internal/src/bin/h2load.rs>) for illustration purposes.

### Compilation time / Size

[`cargo-bloat`](https://github.com/RazrFalcon/cargo-bloat): Finds out what takes most of the space in executables.

```bash
cargo bloat --bin h2load --features h2load | head -20
```

[`cargo-llvm-lines`](https://github.com/dtolnay/cargo-llvm-lines): Measures the number and size of instantiations of each generic function in a program.

```bash
CARGO_PROFILE_RELEASE_LTO=fat cargo llvm-lines --bin h2load --features h2load --package wtx-internal --release | head -20
```

### Performance

Prepare the executables in different terminals.

```bash
h2load -c100 --log-file=/tmp/h2load.txt -m10 -n10000 --no-tls-proto=h2c http://localhost:9000
```

```bash
cargo build --bin h2load --features h2load --profile profiling --target x86_64-unknown-linux-gnu
```

[`samply`](https://github.com/mstange/samply): Command line CPU profiler.

```bash
samply record ./target/x86_64-unknown-linux-gnu/profiling/h2load
```

[`callgrind`](https://valgrind.org/docs/manual/cg-manual.html): Gives global, per-function, and per-source-line instruction counts and simulated cache and branch prediction data.

```bash
valgrind --tool=callgrind --dump-instr=yes --collect-jumps=yes --simulate-cache=yes ./target/x86_64-unknown-linux-gnu/profiling/h2load
```

## RFCs

List of implemented RFCs.

| Specification            | URL                                             |
| ------------------------ | ------------------------------------------------|
| `ALPN`                   | <https://datatracker.ietf.org/doc/html/rfc7301> |
| `ChaCha20`               | <https://datatracker.ietf.org/doc/html/rfc7539> |
| `CSV`                    | <https://datatracker.ietf.org/doc/html/rfc4180> |
| `HPACK`                  | <https://datatracker.ietf.org/doc/html/rfc7541> |
| `HTTP Cookies`           | <https://datatracker.ietf.org/doc/html/rfc6265> |
| `HTTP/2`                 | <https://datatracker.ietf.org/doc/html/rfc9113> |
| `multipart/form-data`    | <https://datatracker.ietf.org/doc/html/rfc7578> |
| `PEM`                    | <https://datatracker.ietf.org/doc/html/rfc7468> |
| `PKCS#8`                 | <https://datatracker.ietf.org/doc/html/rfc5208> |
| `PQ/T Hybrids (TLS 1.3)` | <https://datatracker.ietf.org/doc/html/rfc10024> |
| `RSASSA-PSS`             | <https://datatracker.ietf.org/doc/html/rfc4055> |
| `SMTP (Client)`          | <https://datatracker.ietf.org/doc/html/rfc5321> |
| `TLS 1.3`                | <https://datatracker.ietf.org/doc/html/rfc9846> |
| `URI`                    | <https://datatracker.ietf.org/doc/html/rfc3986> |
| `WebSocket`              | <https://datatracker.ietf.org/doc/html/rfc6455> |
| `WebSocket Compression`  | <https://datatracker.ietf.org/doc/html/rfc7692> |
| `WebSocket Over HTTP/2`  | <https://datatracker.ietf.org/doc/html/rfc8441> |
| `X.509`                  | <https://datatracker.ietf.org/doc/html/rfc5280> |

## Testing structures suffixes

* `Dummy`: Does nothing. It is a placehold.
* `Mock`: Meant to replicate arbitrary operations, i.e., allows custom logic.
* `Stub`: Hardcoded to act according to a set of deterministic operations.

## Compiler flags

Some non-standard options that will influence the final binary. Only use them if you know what you are doing.

### Size

* -C force-frame-pointers=no
* -C force-unwind-tables=no

More size-related parameters can be found at <https://github.com/johnthagen/min-sized-rust>.

### Runtime

* -C llvm-args=--inline-threshold=9999
* -C llvm-args=-enable-dfa-jump-thread
* -C llvm-args=-vectorize-loops
* -C llvm-args=-vectorize-slp
* -C target-cpu=x86-64-v3

### Security

* -C control-flow-guard=yes
* -C relocation-model=pie
* -C relro-level=full
* -Z stack-protector=strong
