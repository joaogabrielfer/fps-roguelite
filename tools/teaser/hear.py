import sys,subprocess,numpy as np; from faster_whisper import WhisperModel
m=WhisperModel('small.en',device='cpu',compute_type='int8',download_root=__import__('os').path.expanduser('~/.cache/fps-teaser/whisper'))
for f in sys.argv[1:]:
    a=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f,'-f','f32le','-ac','1','-ar','16000','-'],capture_output=True).stdout,'<f4')
    s,_=m.transcribe(a,language='en',condition_on_previous_text=False); print(f,[(round(x.start,1),x.text.strip()) for x in s])
