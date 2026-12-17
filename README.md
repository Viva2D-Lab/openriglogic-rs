# openriglogic-rs

Rust bindings for [OpenRigLogic](https://github.com/EpicGames/OpenRigLogic) (RigLogic 4 and the MetaHuman DNA library).

## Crates

- `openriglogic-sys` — raw C FFI bindings and build script (vendors OpenRigLogic v13.5.2 C++ sources, or links a prebuilt library).
- `openriglogic` — safe wrapper around `DnaReader`, `DnaWriter`, `RigLogic`, and `RigInstance`.

Supports reading and writing both binary and JSON `.dna` files (all DNA layers, including geometry, behavior, RBF, twist/swing, and ML extensions), `RigLogic` binary snapshots (`dump`/`restore`), and concurrent evaluation across threads.

## Usage

Add to `Cargo.toml`:

```toml
[dependencies]
openriglogic = "0.1"
```

Basic evaluation loop:

```rust
use openriglogic::{Configuration, DataLayer, DnaReader, RigLogic};

fn main() -> openriglogic::Result<()> {
    let dna = DnaReader::from_file("character.dna", DataLayer::All)?;
    let rl = RigLogic::new(&dna, &Configuration::default())?;
    let mut inst = rl.create_instance()?;

    inst.set_raw_control(0, 0.75);
    inst.calculate();

    println!(
        "joints={} blendshapes={} maps={}",
        inst.joint_outputs().len(),
        inst.blendshape_outputs().len(),
        inst.animated_map_outputs().len(),
    );
    Ok(())
}
```

## Build options

By default, `openriglogic-sys` builds the vendored OpenRigLogic C++ sources as a static library using CMake (requires a C++17 compiler and CMake 3.15+).

Environment variables:

- `OPENRIGLOGIC_LIB_DIR` / `OPENRIGLOGIC_INCLUDE_DIR`: link an existing OpenRigLogic build instead of running CMake.
- `OPENRIGLOGIC_SOURCE_DIR`: build from a local checkout of `EpicGames/OpenRigLogic`.

Optional Cargo features for SIMD backends: `sse`, `avx`, `avx2`, `avx512f`, `fma`, `neon`, `half-floats`.

## License

MIT. See [LICENSE](LICENSE).

MetaHuman character assets and `.dna` files exported from Unreal Engine / Fab are governed by Epic Games' respective asset licenses.
