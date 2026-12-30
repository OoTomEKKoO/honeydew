# pub items/fields/consts whose name occurs only once outside tests
import re,glob,subprocess,collections
fs=[f for f in glob.glob('src/**/*.rs',recursive=True)]+glob.glob('crates/*/src/**/*.rs',recursive=True)+glob.glob('tests/**/*.rs',recursive=True)
txt={f:open(f).read() for f in fs}
def prod(f,t):
    if 'tests' in f or 'snapshot' in f: return ''
    i=t.find('#[cfg(test)]\nmod ')
    t2=t if i<0 or t[i:i+60].split('\n')[1].strip().endswith(';') else t[:i]
    return re.sub(r'//[^\n]*','',t2)
P={f:prod(f,t) for f,t in txt.items()}
cnt=collections.Counter()
for t in P.values(): cnt.update(re.findall(r'\w+',t))
for f,t in P.items():
    if not f.startswith('src/'): continue
    for m in re.finditer(r'\bpub(?:\([a-z]+\))? (?:const fn|fn|const|static|struct|enum|type) (\w+)',t):
        if cnt[m[1]]==1: print(f,m[1])
    for m in re.finditer(r'^\s+pub(?:\([a-z]+\))? (\w+): ',t,re.M):
        if cnt[m[1]]==1: print(f,'FIELD',m[1])
