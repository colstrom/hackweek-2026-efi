# Storage & Versioning

## Memory strategy

* Use **`alloc` with dense integer IDs** (`ModuleId(u16)`, `NetId(u16)`, `PinId(u16)`, `DefId(u16)`) in `sim-core`.
* Keep the settle/tick hot path allocation-free (reuse scratch buffers).
* Do not force `sim-core` into `water`'s fixed-array ceiling; ROMs, graphs, and `rhai` fight it.

## Persistence (`DocumentStore`)

Rely on writable storage (UEFI `SimpleFileSystem` via `uefi::fs::FileSystem`, desktop `std::fs`, WASI preopens, or browser storage), not NVRAM. `justfile` already mounts `fat:rw:.../esp`, so host inspection works immediately.

```rust
pub trait DocumentStore {
    type Error;
    fn list(&self) -> Result<Vec<String>, Self::Error>;
    fn load(&self, name: &str) -> Result<Vec<u8>, Self::Error>;
    fn save(&self, name: &str, bytes: &[u8]) -> Result<(), Self::Error>;
}
```

Rules:

* Treat storage as optional (PXE / read-only media may lack it).
* Keep logical names short ASCII (`BENCH01.BIN`); normalize `\` vs `/` inside the UEFI adapter.
* Reference pins by stable name (`"D0"`, `"CS_N"`), never positional index.
* Persist topology, positions, waypoints, and local `defs`—not transient net voltages.

## Self-contained benches

Store reusable sub-circuits in a **local definition table**, not cross-file links:

```rust
pub struct BenchV1 {
    pub defs: Vec<SubcircuitDefV1>, // defs[i] may only reference defs[0..i]
    pub root: CircuitV1,
}
```

* Import from a part library by **copying** into `defs`, avoiding broken cross-file pin links.
* `SubcircuitDef*` holds topology, `PinContract`, and stage metadata—never live RAM/register state.
* Garbage-collect unreferenced `defs` on save unless explicitly pinned.

## ROM sources

Start with `RomSource::Builtin(id)` backed by `include_bytes!`. Add `RomSource::External(name)` through `DocumentStore` once a basic file picker exists.

## `postcard` + versioned DTOs + `monostate`

`postcard` is positional, not self-describing:

* Do not rely on `#[serde(untagged)]` or `#[serde(default)]` to evolve `postcard` structs.
* Dispatch versions with an externally tagged enum; append new variants and never reorder old ones.
* Freeze shipped `v1::*` types (including nested structs/enums) and migrate via `From<BenchV1> for BenchV2` -> domain `Bench`.
* `#[derive(Debug)]` helps host dumpers and logs *after* decode; versioned types handle schema evolution.
* `monostate::MustBe!` (`no_std`) works well as a compile-checked header/version guard (use explicit integer types like `MustBe!(1u8)`), and shines if DTOs are also encoded in a self-describing desktop format.

```rust
#[derive(Debug, Serialize, Deserialize)]
pub enum BenchEnvelope {
    V1(BenchV1),
    V2(BenchV2),
}
```

Wrap encoded bytes in a small header (`magic`, format tag, optional CRC).
