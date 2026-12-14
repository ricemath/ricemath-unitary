package unitary

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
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

// goFile reads a file of the module folder; tests run in that folder.
func goFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestGoReadmeHasTheSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	want := []string{
		"# unitary, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/unitary.svg)](https://pkg.go.dev/ricemath.com/unitary)"
	if !strings.Contains(readme, badge) {
		t.Error("go/README.md: missing the Go Reference badge")
	}
	var got []string
	inFence := false
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "```") {
			inFence = !inFence
		}
		if !inFence && (strings.HasPrefix(line, "# ") || strings.HasPrefix(line, "## ")) {
			got = append(got, line)
		}
	}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Errorf("go/README.md: headings %q, want %q", got, want)
	}
}

// firstMarkedExample returns the body lines and the output lines of the first marked example.
func firstMarkedExample(t *testing.T) (body, output []string) {
	t.Helper()
	pattern := regexp.MustCompile(`(?ms)^func Example\w*\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n(.*?)\n\}`)
	match := pattern.FindStringSubmatch(goFile(t, "example_test.go"))
	if match == nil {
		t.Fatal("example_test.go: no marked example")
	}
	body = strings.Split(strings.TrimSuffix(match[1], "\n"), "\n")
	for _, line := range strings.Split(match[2], "\n") {
		output = append(output, strings.TrimPrefix(line, "\t// "))
	}
	return body, output
}

// fenceBlock returns the lines of the first fenced block of a kind and the line number of its first line.
func fenceBlock(t *testing.T, doc, kind string) (lines []string, first int) {
	t.Helper()
	all := strings.Split(doc, "\n")
	for i, line := range all {
		if line != "```"+kind {
			continue
		}
		if kind == "go" && !strings.Contains(strings.Join(all[i:min(i+40, len(all))], "\n"), "func main() {") {
			continue
		}
		for j := i + 1; j < len(all); j++ {
			if all[j] == "```" {
				return all[i+1 : j], i + 2
			}
		}
	}
	t.Fatalf("go/README.md: no %s block", kind)
	return nil, 0
}

// compareLines reports each line of got that differs from want, with its line number in the README.
func compareLines(t *testing.T, label string, got, want []string, first int) {
	t.Helper()
	for i := 0; i < max(len(got), len(want)); i++ {
		g, w := "<missing>", "<missing>"
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			t.Errorf("go/README.md:%d: %s line %d: got %q, want %q", first+i, label, i+1, g, w)
		}
	}
}

func TestGoReadmeHoldsTheFirstExample(t *testing.T) {
	readme := goFile(t, "README.md")
	body, output := firstMarkedExample(t)

	code, first := fenceBlock(t, readme, "go")
	start := -1
	for i, line := range code {
		if line == "func main() {" {
			start = i + 1
		}
	}
	if start < 0 || code[len(code)-1] != "}" {
		t.Fatal("go/README.md: the go block has no func main")
	}
	compareLines(t, "code", code[start:len(code)-1], body, first+start)

	text, first := fenceBlock(t, readme, "text")
	compareLines(t, "output", text, output, first)
}

func TestGoDocumentsHaveValidLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			target, _, _ = strings.Cut(target, "#")
			if target == "" {
				continue // a link inside the page
			}
			if strings.Contains(target, "://") || filepath.IsAbs(target) || strings.HasPrefix(target, "..") {
				t.Errorf("go/%s: link %q is not relative to go/ or https", name, match[1])
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("go/%s: link %q: %v", name, match[1], err)
			}
		}
	}
}

func TestGoChangelogTopVersionIsVersion(t *testing.T) {
	changelog := goFile(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if top == nil {
		t.Fatal("go/CHANGELOG.md: no version heading")
	}
	if top[1] != Version {
		t.Errorf("go/CHANGELOG.md: top version %q, want %q", top[1], Version)
	}
	if !strings.Contains(changelog, "`go/v<version>`") {
		t.Error("go/CHANGELOG.md: missing the tag form go/v<version>")
	}
}

func TestGoFolderHasNoReplaceLine(t *testing.T) {
	// The strings are joined here so that this file does not hold them.
	banned := []string{"github.com/ricemath/ricemath-unitary" + "-rust/go", "replace " + "ricemath.com/unitary"}
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		name := entry.Name()
		if entry.IsDir() || (!strings.HasSuffix(name, ".md") && !strings.HasSuffix(name, ".go") && name != "go.mod") {
			continue
		}
		text := goFile(t, name)
		for _, bad := range banned {
			if strings.Contains(text, bad) {
				t.Errorf("go/%s: names %q", name, bad)
			}
		}
	}
}
