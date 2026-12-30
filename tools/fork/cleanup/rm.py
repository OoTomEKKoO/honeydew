"""rm.py file name…: removes items (fn, struct, const, impl of struct) by name"""
import re,sys
src=open((__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/fold.py')).read(); exec(src.split('\ndef lets(')[0].split('if __name__')[0])
d=open((__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/dead.py')).read(); exec(d[d.index('def item('):d.index('bye=[];left=[]')])
f=sys.argv[1]; s=open(f).read()
for n in sys.argv[2:]:
    m=re.search(r'^[ \t]*(?:pub(?:\([a-z]+\))? )?(?:const fn|fn|struct|enum|const|static|type) ('+n+r')\b',s,re.M)
    if not m: print('MISSING',n); continue
    k=m.group(0); a,e=item(s,m.start(1)); s=s[:a]+s[e:]
    if 'struct' in k or 'enum' in k:
        while True:
            m=re.search(r'\nimpl\b[^{;\n]*\b'+n+r'\b[^{\n]*\{',s)
            if not m: break
            e=close(s,m.end()-1)+1; s=s[:m.start()+1]+s[e+1:].lstrip('\n')
open(f,'w').write(s)
