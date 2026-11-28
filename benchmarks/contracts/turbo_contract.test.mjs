// Run from the extracted original, using its TypeScript extension resolver.
import assert from 'node:assert/strict';
import test from 'node:test';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { readFile } from 'node:fs/promises';
const root = process.cwd();
const load = (relative) => import(pathToFileURL(resolve(root, relative)).href);
const { EDITOR_V6_DEFAULT_EXPORT_PROFILE: defaults, planEditorV6Export } = await load('src/shared/editorV6Export.ts');
const { EDITOR_V6_TIMELINE_FPS: fps, EDITOR_V6_AUDIO_SAMPLES_PER_TIMELINE_FRAME: samples } = await load('src/shared/editorV6Timing.ts');
const { encodingArgs } = await load('electron/domains/editorV6/exportEncoding.ts');
const { selectEditorV6ExportEncoder } = await load('electron/domains/editorV6/exportEncoderSelection.ts');
const { createEditorV6ExportExecutionPlan } = await load('electron/domains/editorV6/exportPlanning.ts');
const { renderEditorV6ExportWithFallback } = await load('electron/domains/editorV6/exportFallbackStrategy.ts');
const options = { ...defaults, startFrame: 0, endFrame: 6000, hairAnimationPresetSlot: 2 };
const project = (speech) => ({ timeline: { durationFrames: 6000, tracks: speech ? [{kind:'speech', blocks:[{characterId:'synthetic', startFrame:0,durationFrames:6000}]}] : [] } });

test('production defaults: Turbo 1080p CPU, native compositor disabled, 30 fps', () => {
  assert.equal(defaults.turbo, true); assert.equal(defaults.forceTurbo1080, true);
  assert.equal(defaults.singleWorker, false); assert.equal(defaults.encoder, 'cpu');
  assert.equal(defaults.width, 1920); assert.equal(defaults.height, 1080);
  assert.notEqual(defaults.nativeRenderer, true); assert.equal(fps, 30); assert.equal(samples, 1600);
});
test('bundled manifest requires OpenH264 and AAC; CPU probes x264 first', async () => {
  const manifest = JSON.parse(await readFile(resolve(root,'resources/video-tools.manifest.json'),'utf8'));
  assert.ok(manifest.requiredEncoders.includes('libopenh264')); assert.ok(manifest.requiredEncoders.includes('aac'));
  const attempts = [];
  assert.equal(await selectEditorV6ExportEncoder('cpu', async name => { attempts.push(name); return name==='libopenh264'; }), 'libopenh264');
  assert.deepEqual(attempts,['libx264','libopenh264']);
});
test('OpenH264 arguments preserve bitrate, color, frame order and no skipping', () => {
  const args = encodingArgs('libopenh264',4);
  for (const [k,v] of Object.entries({'-b:v':'12M','-rc_mode':'quality','-allow_skip_frames':'0','-pix_fmt':'yuv420p','-color_range':'tv','-colorspace':'bt709','-color_primaries':'bt709','-color_trc':'bt709','-profile:v':'high','-level:v':'4.1','-g':'60','-bf':'0','-video_track_timescale':'30000'})) assert.equal(args[args.indexOf(k)+1],v,k);
});
test('200s plan: two ranges normally; linked speech splits into ten contiguous 600-frame ranges', () => {
  assert.equal(planEditorV6Export(options,6000).length,2);
  const plan = createEditorV6ExportExecutionPlan(project(true),options,{},'win32');
  assert.equal(plan.parts.length,10);
  plan.parts.forEach((p,i)=>{ assert.equal(p.startFrame,i*600);assert.equal(p.endFrame,(i+1)*600); });
});
test('CPU Turbo requests four workers; forced Turbo failure is not silently retried', async () => {
  const parts = createEditorV6ExportExecutionPlan(project(true), options, {}, 'win32').parts;
  let workers;
  const deps = { options, plannedParts:parts, requestedPartCount:2, speechInRange:true, encoder:'libopenh264', signal:new AbortController().signal, report:{attempts:[],fallback:false}, progress:()=>{}, renderAttempt:async(p,e,n)=>{workers=n;return []}, finishMeasured:async()=>{}, selectFallbackEncoder:async()=>{throw Error('unexpected fallback')}, formatError:e=>String(e) };
  await renderEditorV6ExportWithFallback(deps); assert.equal(workers,4);
  await assert.rejects(renderEditorV6ExportWithFallback({...deps,renderAttempt:async()=>{throw Error('synthetic failure')}}),/Turbo obrigatório falhou/);
  assert.equal(deps.report.fallback,false);
});
