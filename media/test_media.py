import hashlib,json,os,shutil,subprocess,sys,tempfile,unittest,threading
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path[:0]=[str(ROOT/'contracts'),str(ROOT/'fixtures')]
from generate_rig import demo
from rig_plan import compile_rig
from rig_export import export,media_tools,preview_frame,video_filter

class MediaTests(unittest.TestCase):
    def test_real_decoded_media(self):
        renderer=os.environ.get('NYMI_RENDERER')
        if not renderer:self.skipTest('NYMI_RENDERER not configured')
        ffmpeg,_=media_tools()
        with tempfile.TemporaryDirectory() as temp:
            p=Path(temp);doc=demo();doc['background']=0
            plan=p/'rig.nmp';compile_rig(doc,plan)
            source=p/'source.mkv';voice=p/'voice.wav'
            subprocess.run([ffmpeg,'-hide_banner','-loglevel','error','-f','lavfi','-i','testsrc2=size=320x240:rate=24:duration=3','-f','lavfi','-i','sine=frequency=440:sample_rate=44100:duration=3','-c:v','ffv1','-c:a','pcm_s16le',str(source)],check=True,timeout=60)
            subprocess.run([ffmpeg,'-hide_banner','-loglevel','error','-f','lavfi','-i','sine=frequency=880:sample_rate=48000:duration=2','-c:a','pcm_s16le',str(voice)],check=True,timeout=60)
            raw=subprocess.check_output([renderer,'--rig',str(plan)],timeout=30)
            composite=subprocess.run([ffmpeg,'-hide_banner','-loglevel','error','-nostdin','-filter_complex_threads','1',
                '-f','rawvideo','-pix_fmt','rgba','-s','320x240','-r','30','-i','pipe:0','-i',str(source),
                '-filter_complex',video_filter(320,240,60,12),'-map','[video]','-pix_fmt','rgba','-f','rawvideo','pipe:1'],
                input=raw,capture_output=True,check=True,timeout=30).stdout
            stride=320*240*4;self.assertEqual(len(composite),60*stride)
            for frame in (0,17,30,59):
                self.assertEqual(preview_frame(plan,renderer,source,frame,start=12),composite[frame*stride:(frame+1)*stride])
            output=p/'video.mp4';result=export(plan,renderer,source,voice,output,start=12)
            self.assertEqual(result['frames'],60);self.assertEqual(result['pts_step'],1000)
            with self.assertRaises(FileExistsError):export(plan,renderer,source,voice,output)
            cancel=p/'cancel';cancel.touch()
            with self.assertRaises(RuntimeError):export(plan,renderer,source,voice,p/'cancelled.mp4',cancel=cancel)
            self.assertFalse((p/'cancelled.mp4').exists())
            cancel.unlink()
            if os.name=='posix':
                slow=p/'slow-renderer'
                slow.write_text('#!/usr/bin/env python3\nimport time\ntime.sleep(15)\n',encoding='utf-8')
                slow.chmod(0o700)
                timer=threading.Timer(.15,cancel.touch);timer.start()
                try:
                    with self.assertRaisesRegex(RuntimeError,'cancelled'):
                        export(plan,slow,source,voice,p/'mid-cancel.mp4',cancel=cancel)
                finally:
                    timer.cancel();timer.join()
                self.assertFalse((p/'mid-cancel.mp4').exists())
                cancel.unlink()
                result['inflight_cancel_passed']=True
            with self.assertRaises(RuntimeError):export(plan,renderer,p/'missing.mkv',voice,p/'invalid.mp4')
            self.assertFalse((p/'invalid.mp4').exists())
            other=export(plan,renderer,source,voice,p/'second.mp4',start=12)
            def decoded_hash(path,stream,fmt,codec):
                raw=subprocess.check_output([ffmpeg,'-hide_banner','-loglevel','error','-i',str(path),'-map',stream,'-c',codec,'-f',fmt,'pipe:1'],timeout=60)
                return hashlib.sha256(raw).hexdigest()
            result['preview_frames_exact']=4
            result['container_hash_equal']=result['sha256']==other['sha256']
            v1=decoded_hash(output,'0:v:0','rawvideo','rawvideo');v2=decoded_hash(p/'second.mp4','0:v:0','rawvideo','rawvideo')
            a1=decoded_hash(output,'0:a:0','s16le','pcm_s16le');a2=decoded_hash(p/'second.mp4','0:a:0','s16le','pcm_s16le')
            result.update({'decoded_video_sha256':v1,'decoded_audio_sha256':a1,'decoded_video_equal':v1==v2,'decoded_audio_equal':a1==a2})
            print(json.dumps(result,indent=2))
            self.assertEqual(v1,v2,'decoded video differs');self.assertEqual(a1,a2,'decoded audio differs')
            dest=Path(os.environ.get('NYMI_MEDIA_REPORT',p/'report'));dest.mkdir(parents=True,exist_ok=True)
            shutil.copy2(output,dest/'rig-media.mp4');(dest/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
            print(json.dumps(result,indent=2))
if __name__=='__main__':unittest.main()
