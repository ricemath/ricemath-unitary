import re, sys
p = "docs/c-api.md"
t = open(p).read()
t = re.sub(r"^(- \*\*In plain words:\*\*[^\n]*)\n(?!\n)", r"\1\n\n", t, flags=re.M)
open(p, "w").write(t)
