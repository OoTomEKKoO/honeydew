"""dead.py [test]: removes what the compiler calls dead in the lib build; prints what it removed and what is left."""
import sys,re,json,subprocess,importlib.util
sys.path.insert(0,(__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/'))
src=open((__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/fold.py')).read()
exec(src.split('\ndef lets(')[0].split('if __name__')[0])
args=['cargo','check','-p','honeydew','--message-format','json']+(['--tests'] if 'test' in sys.argv else ['--lib'])
out=subprocess.run(args,capture_output=True,text=True).stdout
msgs={}
for l in out.split('\n'):
    if not l.startswith('{'): continue
    d=json.loads(l)
    if d.get('reason')!='compiler-message': continue
    m=d['message']
    for sp in m['spans']:
        if sp['is_primary']: msgs[(sp['file_name'],sp['line_start'],sp['column_start'])]=(m['level'],m['message'],(m.get('code') or {}).get('code'))
KEEP=set(a for a in sys.argv[1:] if a!='test')
def item(s,pos):
    "the item whose name stands at pos: (start,end)"
    ls=s.rfind('\n',0,pos)+1
    # up over docs and attributes
    while True:
        pl=s.rfind('\n',0,ls-1)+1
        t=s[pl:ls].strip()
        if ls>0 and (t.startswith('///') or t.startswith('#[')): ls=pl
        else: break
    i=pos
    while True:
        k=skip(s,i)
        if k is not None: i=k; continue
        if s[i]==';': e=i+1; break
        if s[i]=='{': e=close(s,i)+1; break
        if s[i] in '([': i=close(s,i)+1; continue
        i+=1
    if s[e:e+1]==';': e+=1
    if s[e:e+1]=='\n': e+=1
    if s[e:e+1]=='\n' and (s[:ls].endswith('\n\n') or s[:ls].rstrip().endswith('{')): e+=1
    return ls,e
bye=[];left=[]
files={}
for (f,l,c),(lev,msg,code) in msgs.items(): files.setdefault(f,[]).append((l,c,lev,msg,code))
for f,ms in files.items():
    if not f.startswith('src/'): continue
    s=open(f).read(); off=[0]
    for L in s.split('\n'): off.append(off[-1]+len(L.encode())+1)
    b=s.encode()
    cuts=[]
    for l,c,lev,msg,code in ms:
        pos=len(b[:off[l-1]].decode())+c-1
        name=re.match(r'\w+',s[pos:]); name=name and name.group(0)
        if code=='dead_code' and not msg.startswith('field') and 'variant' not in msg and name not in KEEP:
            a,e=item(s,pos); cuts.append((a,e)); bye.append((f,name,s[a:e].count('\n')))
            if re.match(r'(struct|enum)',msg):
                for m in re.finditer(r'\nimpl\b[^{;]*\b'+name+r'\b[^{]*\{',s): 
                    e2=close(s,m.end()-1)+1; cuts.append((m.start()+1,e2+1)); bye.append((f,'impl '+name,s[m.start():e2].count('\n')))
        elif code=='unused_variables' and re.search(r'\n\s*let (mut )?$',s[:pos]) and re.match(r'\w+(: [^=]*)? = ',s[pos:]):
            a=s.rfind('\n',0,pos)+1; i=pos
            while s[i]!=';' :
                k=skip(s,i)
                if k is not None: i=k; continue
                i=close(s,i)+1 if s[i] in O else i+1
            e=i+2; cuts.append((a,e)); bye.append((f,'let '+' '.join(s[a:e].split())[:160],0))
        elif code=='unreachable_code':
            # to the end of the enclosing block, with a `continue;` before it
            a=s.rfind('\n',0,pos)+1; i=pos
            while s[i]!='}':
                k=skip(s,i)
                if k is not None: i=k; continue
                i=close(s,i)+1 if s[i] in O else i+1
            e=s.rfind('\n',0,i)+1; cuts.append((a,e)); bye.append((f,'UNREACHABLE after: '+' '.join(s[max(0,a-90):a].split()),s[a:e].count('\n')))
        elif code=='unused_imports' or code=='unused_parens': pass
        else: left.append(f'{f}:{l}:{c} {lev} {msg}')
    cuts.sort(); o=''; last=0
    for a,e in cuts:
        if a<last: 
            last=max(last,e); continue
        o+=s[last:a]; last=e
    o+=s[last:]
    open(f,'w').write(o)
for x in bye: print('-',*x)
print('LEFT'); print(*left,sep='\n')
