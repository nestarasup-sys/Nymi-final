# Nymi renderer candidate (Rust)

This candidate consumes the NMP1 plan documented in ../contracts. No unsafe Rust in the crate. CPU reference uses premultiplied integer RGBA8, validated input, clipped sprites and bounded output. Optional wgpu 24.0.5 compute backend uses one invocation per pixel, persistent textures/sprite/output/readback buffers and synchronous readback. Explicit --gpu never silently falls back; stderr identifies the adapter and driver. The shader loops over all sprites per pixel; not an optimized production pipeline, and software Vulkan is a correctness check, not GPU hardware performance.

```sh
cargo test --manifest-path render-rs/Cargo.toml
cargo build --release --features gpu --manifest-path render-rs/Cargo.toml
python contracts/scene_plan.py fixture.nmp
render-rs/target/release/nymi-render-lab --cpu fixture.nmp > cpu.rgba
render-rs/target/release/nymi-render-lab --gpu fixture.nmp > gpu.rgba
python benchmarks/compare_plan.py --cpp build/nymi_plan_render --rust render-rs/target/release/nymi-render-lab --gpu
```

No UI, video decode, texture filtering, color management, real assets or hardware encoding yet. CI runs software Vulkan and Windows CPU; physical GPU, driver and end-to-end real workloads remain required. Cargo.lock produced by CI, should be committed before production selection.
