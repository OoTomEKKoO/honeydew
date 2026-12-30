"""Fold `styled(..)`/`housed(..)` == true through Rust source."""
import re,sys
CALL=re.compile(r'!?\s*(?:crate::ui::)?sheet::(?:styled|housed)\(')
def skip(s,i):
    """i at start of a token: returns index after string/char/comment if there, else None"""
    if s.startswith('//',i): 
        j=s.find('\n',i); return j if j>=0 else len(s)
    if s[i]=='"':
        j=i+1
        while s[j]!='"': j+=2 if s[j]=='\\' else 1
        return j+1
    if s[i]=="'" :
        m=re.match(r"'(\\.[^']*|[^\\'])'",s[i:])
        if m: return i+m.end()
    return None
O='([{';C=')]}'
def close(s,i):
    d=0
    while True:
        k=skip(s,i)
        if k is not None: i=k; continue
        if s[i] in O: d+=1
        elif s[i] in C:
            d-=1
            if d==0: return i
        i+=1
def block_end(s,i):
    "end of the block enclosing position i"
    d=0
    while i<len(s):
        k=skip(s,i)
        if k is not None: i=k; continue
        if s[i] in O: d+=1
        elif s[i] in C:
            d-=1
            if d<0: return i
        i+=1
    return i
def expr_end(s,i):
    "end of a match-arm expr starting at i (after =>): index of , or closing"
    if s[i]=='{': return close(s,i)+1
    while True:
        k=skip(s,i)
        if k is not None: i=k; continue
        if s[i] in O: i=close(s,i)+1; continue
        if s[i]==',' or s[i] in C: return i
        i+=1
def lets(inner):
    "names bound by lets at depth 0"
    out=set(); i=0
    while i<len(inner):
        k=skip(inner,i)
        if k is not None: i=k; continue
        if inner[i] in O: i=close(inner,i)+1; continue
        m=re.match(r'let\b([^=;]*)',inner[i:])
        if m and (i==0 or not (inner[i-1].isalnum() or inner[i-1]=='_')) and not re.search(r'(if|while|&&)\s*$',inner[:i]):
            out|=set(re.findall(r'\b[a-z_]\w*\b',m.group(1).split(':')[0]))
        i+=1
    return out-{'mut','ref'}
def splice(s,st,en,new):
    "put the block/expr `new` in place of s[st:en] in statement position"
    e=block_end(s,en); rest=s[en:e]
    inner=new[1:-1] if new.startswith('{') and close(new,0)==len(new)-1 else new
    # ends in a return: what follows is dead
    lines=[l for l in inner.strip().split('\n')]
    i=0; last=0; txt=inner.rstrip()
    d=0; j=0; starts=[0]
    while j<len(txt):
        k=skip(txt,j)
        if k is not None: j=k; continue
        if txt[j] in O: j=close(txt,j)+1; continue
        if txt[j]==';' and txt[j+1:].strip(): starts.append(j+1)
        j+=1
    tail=txt[starts[-1]:].strip()
    if re.match(r'return\b',tail) and re.search(r'\S',rest):
        cut=txt[:starts[-1]]+'\n'+re.sub(r'^return\s*','',tail).rstrip(';')+'\n'
        # only when the enclosing block is a function's body is that the value; keep `return` else
        return s[:st]+cut+s[e:]
    if rest.strip():
        t=inner.rstrip()
        if t and t[-1] not in ';}': inner=t+';\n'
        if any(re.search(r'\b'+n+r'\b',rest) for n in lets(inner)): inner='{'+inner+'}'
    return s[:st]+inner+s[en:]
def run(s):
    import os
    if os.environ.get('FOLD'): s=re.sub(os.environ['FOLD'],'TRUE',s)
    # calls
    while True:
        m=re.search(r'(?:crate::ui::)?sheet::(?:styled|housed)\(',s)
        if not m: break
        e=close(s,m.end()-1)
        s=s[:m.start()]+'TRUE'+s[e+1:]
    # lets
    while True:
        m=re.search(r'\n[ \t]*let (\w+) = TRUE;',s)
        if not m: break
        n=m.group(1); e=block_end(s,m.end())
        body=s[m.end():e]
        body=re.sub(r'(?<![\w.])'+n+r'(?![\w(:])(?!\s*=[^=>])','TRUE',body)
        s=s[:m.start()]+body+s[e:]
    ch=True
    while ch:
        ch=False
        t=s
        s=re.sub(r'!TRUE\b','FALSE',s); s=re.sub(r'!FALSE\b','TRUE',s)
        s=re.sub(r'\bTRUE\s*&&\s*(?!let\b)','',s)
        s=re.sub(r'\s*&&\s*TRUE\b','',s)
        s=re.sub(r'\bFALSE\s*\|\|\s*','',s); s=re.sub(r'\s*\|\|\s*FALSE\b','',s)
        s=re.sub(r'\(TRUE\)(?=\s*(&&|\|\|))','TRUE',s)
        # if
        for m in re.finditer(r'(else\s+)?if (TRUE|FALSE)\s*\{',s):
            a=m.end()-1; ae=close(s,a); rest=re.match(r'\s*else\s*(?=[{i])',s[ae+1:])
            A=s[a:ae+1]
            if rest:
                b=ae+1+rest.end()
                if s[b]=='{': be=close(s,b)+1
                else:
                    # else if chain: find its end
                    q=b
                    while True:
                        br=q
                        while s[br]!='{' : 
                            k=skip(s,br); br=k if k is not None else (close(s,br)+1 if s[br] in '([' else br+1)
                        be=close(s,br)+1
                        r2=re.match(r'\s*else\s*',s[be:])
                        if not r2: break
                        q=be+r2.end()
                B=s[b:be]
            else: be=ae+1; B=None
            if m.group(2)=='TRUE': new=(m.group(1) or '')+A
            else:
                if B is None:
                    new='' if not m.group(1) else None
                    if new is None:
                        # drop the else
                        st=len(s[:m.start()].rstrip()); s=s[:st]+s[be:]; ch=True; break
                else: new=(m.group(1) or '')+B
            if not m.group(1) and new.startswith('{'):
                before=s[:m.start()].rstrip()
                stmt=before and before[-1] in ';{}'
                inner=new[1:-1]
                if stmt:
                    s=splice(s,m.start(),be,new); ch=True; break
                if not stmt and re.search(r'(=|return|=>|\(|,)$',before) and not re.search(r';',inner): new=inner.strip()
            s=s[:m.start()]+new+s[be:]; ch=True; break
        if ch: continue
        for m in re.finditer(r'match (TRUE|FALSE)\s*\{',s):
            a=m.end()-1; ae=close(s,a)
            i=a+1; arms={}
            while True:
                r=re.match(r'(\s|//[^\n]*\n)*',s[i:]); i+=r.end()
                if i>=ae: break
                p=re.match(r'(true|false|_)\s*=>\s*',s[i:])
                if not p: arms=None; break
                st=i+p.end(); en=expr_end(s,st); arms[p.group(1)]=s[st:en]; i=en
                if s[i]==',': i+=1
            if arms is None: continue
            v=m.group(1).lower(); new=arms.get(v,arms.get('_'))
            before=s[:m.start()].rstrip()
            if before[-1:] in ';{}':
                s=splice(s,m.start(),ae+1,new); ch=True; break
            s=s[:m.start()]+new+s[ae+1:]; ch=True; break
        if s!=t: ch=True
    return s
if __name__=='__main__':
    for p in sys.argv[1:]:
        s=open(p).read(); n=run(s)
        open(p,'w').write(n)
        for i,l in enumerate(n.split('\n'),1):
            if re.search(r'\b(TRUE|FALSE)\b',l): print(f'{p}:{i}: {l.strip()[:150]}')
        open(p,'w').write(re.sub(r'\bTRUE\b','true',re.sub(r'\bFALSE\b','false',n)))
