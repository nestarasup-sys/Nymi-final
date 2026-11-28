// Copy into the isolated legacy root; do not run from the user's data directory.
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import {editorV6DocumentSchema} from './src/shared/editorV6Schema.ts'
import {resolveEditorV6StaticElementsAtFrame} from './src/shared/editorV6TimelineCore.ts'
const project=editorV6DocumentSchema.parse(JSON.parse(await readFile(process.argv[2],'utf8')))
const expected=JSON.parse(await readFile(process.argv[3],'utf8'))
const actual=expected.map(({frame})=>{const e=resolveEditorV6StaticElementsAtFrame(project,frame);return{frame,ids:e.map(x=>x.id),xs:e.map(x=>x.x)}})
assert.deepEqual(actual,expected)
console.log(JSON.stringify({scope:'original schema + static temporal resolver, synthetic fixture',frames:actual}))
