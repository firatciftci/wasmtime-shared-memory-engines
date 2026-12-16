# wasmtime-shared-memory-engines

The program creates two Wasmtime 51.0.1 engines with the same `Config`. It creates one `SharedMemory` on the first engine, and it compiles one module that imports it on each engine.

```sh
cargo run
```

```
same engine: ok
other engine, same config: cross-`Store` instantiation is not currently supported
```
