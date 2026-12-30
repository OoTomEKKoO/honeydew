cd "$(git rev-parse --show-toplevel)"; set -- tools/fork/cleanup
for i in 1 2 3 4; do cargo fix -q --lib -p honeydew --allow-dirty --allow-staged --broken-code 2>/dev/null >/dev/null; python3 $1/dead.py | tee $1/l.txt; grep -q '^-' $1/l.txt || break; done
cargo fmt
