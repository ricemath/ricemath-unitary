/^    2[0-9][0-9]: / {
  line = $0
  sub(/^ +/, "", line)
  n = line; sub(/:.*/, "", n)
  rest = line; sub(/^[0-9]+: [a-z_0-9]+::/, "", rest)
  f = rest; sub(/\(.*/, "", f)
  a = rest; sub(/^[a-z_0-9]+\(/, "", a); sub(/\) \[.*/, "", a)
  gsub(/"/, "", a)
  print "| " n " | " f " | " a " |"
}
