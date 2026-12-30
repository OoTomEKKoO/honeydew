import re,subprocess
src=open((__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/fold.py')).read()
exec(src.split('\ndef splice(')[0])
fs=subprocess.run("git diff --name-only HEAD -- src",shell=True,capture_output=True,text=True).stdout.split()
for f in fs:
    s=open(f).read(); old=subprocess.run(['git','show','HEAD:'+f],capture_output=True,text=True).stdout
    pos=0
    while True:
        m=re.compile(r'^[ \t]*\{\n',re.M).search(s,pos)
        if not m: break
        pos=m.end()
        # previous non-comment line
        prev=[l for l in s[:m.start()].split('\n')[:-1] if l.strip() and not l.strip().startswith('//')][-1].strip()
        if prev[-1] not in ';{}' : continue
        o=m.end()-2; e=close(s,o); inner=s[o+1:e]; rest=s[e+1:block_end(s,e+1)]
        first=[l.strip() for l in inner.split('\n') if l.strip()]
        ln=s[:o].count('\n')+1
        if first and first[0] in old and re.search(r'^\s*\{\n(\s*//.*\n)*\s*'+re.escape([x for x in first if not x.startswith('//')][0]),old,re.M):
            print('ORIG',f,ln); continue
        clash=[n for n in lets(inner) if re.search(r'\b'+n+r'\b',rest)]
        if clash: print('KEEP',f,ln,clash); continue
        t=inner.rstrip()
        if t[-1] not in ';}' and rest.strip(): t+=';'
        s=s[:m.start()]+t.lstrip('\n')+s[e+1:]; print('unwrapped',f,ln); pos=m.start()
    open(f,'w').write(s)
