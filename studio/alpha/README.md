# Nymi Alpha 01 — Windows x64

Experimental: open a project folder, create synthetic demo, import Editor V6 JSON subset, timeline scrub/play, edit selected part first keyframe, canvas drag (commit on release), opacity, undo/redo, save and recover. CPU oracle preview in bounded background worker, one latest request and one result queued, no silent GPU fallback. A 6000-frame demo stores only keyframes, not a full raster sequence. The display shell uses egui/Glow, NOT a shared DX12 texture. Partial import displays limitations; no equivalent video export yet. Not final UX, character authoring, media or full timeline editing.

Open Nymi Alpha EXE normally and click Novo exemplo / Abrir projeto / Importar V6 JSON. Choose a folder; new projects use a new subfolder. Only use synthetic/copies, never use live legacy data root. Save creates immutable generations on local NTFS. Do not edit assets/revisions manually. Original legacy JSON is archived by content hash. No automatic cleanup.
