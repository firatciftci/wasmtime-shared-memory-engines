use wasmtime::{Config, Engine, Instance, MemoryType, Module, SharedMemory, Store};

fn engine() -> anyhow::Result<Engine> {
    let mut config = Config::new();
    config.wasm_threads(true);
    config.shared_memory(true);
    Ok(Engine::new(&config)?)
}

fn main() -> anyhow::Result<()> {
    let a = engine()?;
    let b = engine()?;
    let memory = SharedMemory::new(&a, MemoryType::shared(1, 1)?)?;
    let wat = r#"(module (import "env" "memory" (memory 1 1 shared)))"#;

    let mut store_a = Store::new(&a, ());
    let module_a = Module::new(&a, wat)?;
    match Instance::new(&mut store_a, &module_a, &[memory.clone().into()]) {
        Ok(_) => println!("same engine: ok"),
        Err(e) => println!("same engine: {e:#}"),
    }

    let mut store_b = Store::new(&b, ());
    let module_b = Module::new(&b, wat)?;
    match Instance::new(&mut store_b, &module_b, &[memory.into()]) {
        Ok(_) => println!("other engine, same config: ok"),
        Err(e) => println!("other engine, same config: {e:#}"),
    }
    Ok(())
}
