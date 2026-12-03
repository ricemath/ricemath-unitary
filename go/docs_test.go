package unitary

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDoc(t, "docs/go.md")
	source := readGoDoc(t, "go/example_test.go")
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n(.*?)\n\}`)
	examples := pattern.FindAllStringSubmatch(source, -1)
	if len(examples) != 2 {
		t.Fatalf("want two marked examples, found %d", len(examples))
	}
	var outputs []string
	for _, example := range examples {
		code := strings.Split(strings.TrimSuffix(example[2], "\n"), "\n")
		for i, line := range code {
			code[i] = strings.TrimPrefix(line, "\t")
		}
		block := "```go\n" + strings.Join(code, "\n") + "\n```"
		if !strings.Contains(doc, block) {
			t.Errorf("docs/go.md: missing Go block for %s: want\n%s", example[1], block)
		}
		for _, line := range strings.Split(example[3], "\n") {
			outputs = append(outputs, strings.TrimPrefix(line, "\t// "))
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, tail, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md: missing marked output block")
	}
	actual, _, ok := strings.Cut(tail, "\n```")
	if !ok {
		t.Fatal("docs/go.md: unterminated output block")
	}
	lines := strings.Split(actual, "\n")
	firstLine := strings.Count(doc[:len(doc)-len(tail)], "\n") + 1
	for i := 0; i < max(len(lines), len(outputs)); i++ {
		got, want := "<missing>", "<missing>"
		if i < len(lines) {
			got = lines[i]
		}
		if i < len(outputs) {
			want = outputs[i]
		}
		if got != want {
			t.Errorf("docs/go.md:%d: output line %d: got %q, want %q", firstLine+i, i+1, got, want)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDoc(t, "docs/go.md")
	file, err := parser.ParseFile(token.NewFileSet(), "weyl_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, declaration := range file.Decls {
		fn, ok := declaration.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			instance, ok := pair.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := instance.X.(*ast.Ident)
			if !ok {
				return true
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("docs/go.md: missing Go function %s", name.Name)
			}
			return true
		})
	}
	if count != 56 {
		t.Errorf("want 56 functions from the port map, found %d", count)
	}
}
