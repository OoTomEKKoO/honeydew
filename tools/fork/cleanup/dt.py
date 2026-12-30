"""dt.py file name…: removes fns (tests, helpers) and logs the tests in gone.txt"""
import sys,re
src=open((__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/dead.py')).read()
S0=(__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/')
exec(open(S0+'fold.py').read().split('\ndef lets(')[0])
exec(src[src.index('def item('):src.index('bye=[];')])
f=sys.argv[1]; s=open(f).read()
for n in sys.argv[2:]:
    m=re.search(r'\bfn '+n+r'\b',s) or re.search(r'\b(const|struct|type) '+n+r'\b',s)
    if not m: print('MISSING',n); continue
    a,e=item(s,m.start()+m.group(0).index(n))
    # fn line may have pub etc: start at line start is handled
    if '#[test]' in s[a:m.start()]: open(S0+'gone.txt','a').write(f'{f} {n}\n')
    s=s[:a]+s[e:]
    if re.search(r'\b'+n+r'\b',s): print('still used',n)
open(f,'w').write(s)
