# UI laboratory — Rust egui and Qt Widgets

Both consume the same NMP2 plan and renderer; no separate pose evaluator. Rust uses in-process RigPlan and eframe/egui 0.31.1 (native GL shell); Qt 6 via PySide6 uses the Rust frame CLI (CPU + subprocess). Canvas, frame scrub, draw command selection, opacity and undo, zoom in Rust, docking in Qt. Edits are temporary command edits, not persisted authoring documents; Qt supports one override per frame. Neither is the final UI, nor a fair latency benchmark (different IPC). No shared GPU texture, interactive audio or full accessibility/IME/DPI validation yet. Qt smoke offscreen saves a screenshot, Rust smoke opens a native window under Xvfb and checks seek/edit/undo. Licensing and production packaging remain open.

Generate fixture and build renderer:
```
python fixtures/generate_rig.py rig.json
python contracts/rig_plan.py rig.json rig.nmp
cargo build --locked --release --manifest-path render-rs/Cargo.toml
cargo run --manifest-path studio/rust/Cargo.toml -- rig.nmp
python -m pip install PySide6==6.8.3
python studio/qt/app.py render-rs/target/release/nymi-render-lab rig.nmp
```

## Windows experimental
[Artefatos da CI](https://github.com/nestarasup-sys/Nymi-final/actions/runs/46094020973#artifacts) — rust-studio-lab-windows. Extraia, abra terminal e execute o EXE passando o caminho do rig.nmp. A compilação Windows foi confirmada; janela testada apenas no Linux/Xvfb. Não é instalador nem editor final. O Qt também possui captura de tela no artefato qt-prototype.
