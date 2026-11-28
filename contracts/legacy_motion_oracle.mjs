// Run against the immutable source, not a manually transcribed oracle.
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const root=process.argv[2];if(!root)throw Error('provide reference/source root');
const { motionEase,motionAngle,interpolateEditorV6Pose }=await import(pathToFileURL(resolve(root,'src/shared/editorV6MotionInterpolation.ts')));
const a={id:'limb',x:12,y:30,width:40,height:64,rotation:170,jointAnchor:{x:32,y:30}};
const b={id:'limb',x:50,y:16,width:54,height:80,rotation:-170,jointAnchor:{x:77,y:16}};
const pose=p=>({width:256,height:256,parts:[p],layerOrder:['limb'],hiddenPartIds:[]});
const samples=[-1,0,.125,.25,.5,.75,.875,1,2];
console.log(JSON.stringify({sourceRevision:'d7266a28',ease:samples.map(t=>({t,expected:motionEase(t)})),angle:[[170,-170],[-170,170],[0,180],[180,0],[350,10]].flatMap(([a,b])=>[0,.25,.5,1].map(t=>({a,b,t,expected:motionAngle(a,b,t)}))),pivot:[0,.25,.5,.75,1].map(t=>({a,b,t,expected:interpolateEditorV6Pose(pose(a),pose(b),t).parts[0]}))},null,2));
