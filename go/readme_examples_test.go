package unitary

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// readmeExample is one example of go/README.md: a go block and the text block after it.
type readmeExample struct {
	code, want string
	line       int
}

// readmeExamples returns each go block that is followed by an Output: line and a text block.
func readmeExamples(t *testing.T) []readmeExample {
	t.Helper()
	lines := strings.Split(goFile(t, "README.md"), "\n")
	var found []readmeExample
	for i := 0; i < len(lines); i++ {
		if lines[i] != "```go" {
			continue
		}
		j := i + 1
		for lines[j] != "```" {
			j++
		}
		code := strings.Join(lines[i+1:j], "\n")
		if j+4 >= len(lines) || lines[j+2] != "Output:" || lines[j+4] != "```text" {
			t.Errorf("go/README.md:%d: the go block has no Output: line and text block after it", i+1)
			continue
		}
		k := j + 5
		for lines[k] != "```" {
			k++
		}
		found = append(found, readmeExample{code, strings.Join(lines[j+5:k], "\n"), i + 1})
		i = k
	}
	return found
}

// runProgram runs source as package main in a temporary folder of this module and returns its output.
func runProgram(t *testing.T, source string) string {
	t.Helper()
	const dir = "doctmprun"
	if err := os.MkdirAll(dir, 0o750); err != nil {
		t.Fatal(err)
	}
	defer func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Error(rmErr)
		}
	}()
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./doctmprun").CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return strings.TrimSuffix(string(out), "\n")
}

func TestGoReadmeExamplesRunAndMatch(t *testing.T) {
	var snippets []readmeExample
	for _, example := range readmeExamples(t) {
		if strings.HasPrefix(example.code, "package main") {
			if got := runProgram(t, example.code+"\n"); got != example.want {
				t.Errorf("go/README.md:%d: program output %q, want %q", example.line, got, example.want)
			}
			continue
		}
		snippets = append(snippets, example)
	}
	if len(snippets) < 26 {
		t.Fatalf("want an example for each of the 26 documented functions, found %d snippets", len(snippets))
	}
	// One program runs all snippets, each in its own function, to keep the test fast.
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"fmt\"\n\t\"math\"\n\n\tunitary \"ricemath.com/unitary\"\n)\n\nvar _ = math.Pi\n\n")
	for i, example := range snippets {
		program.WriteString(fmt.Sprintf("func ex%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(example.code, "\n", "\n\t")))
	}
	program.WriteString("func main() {\n")
	for i := range snippets {
		program.WriteString(fmt.Sprintf("\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i))
	}
	program.WriteString("}\n")
	parts := strings.Split(runProgram(t, program.String()), "=== ")[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("ran %d snippets, got %d outputs", len(snippets), len(parts))
	}
	for i, example := range snippets {
		_, got, _ := strings.Cut(parts[i], "\n")
		if strings.TrimSuffix(got, "\n") != example.want {
			t.Errorf("go/README.md:%d: output %q, want %q", example.line, got, example.want)
		}
	}
}

func TestGoReadmeHasASectionForEachFunction(t *testing.T) {
	readme := goFile(t, "README.md")
	names := []string{
		"Rx",
		"Ry",
		"Rz",
		"U3",
		"CanonicalGate",
		"Kron",
		"SpecialUnitary",
		"MagicBasis",
		"FromMagicBasis",
		"SymmetricUnitaryEigen",
		"UnitarityDefect",
		"TraceOverlap",
		"ProcessFidelity",
		"AverageGateFidelity",
		"AverageGateInfidelity",
		"FrobeniusDistance",
		"PhaseInvariantDistance",
		"ZyzAngles",
		"U3Angles",
		"ZxzAngles",
		"WeylChamber",
		"WeylCoordinates",
		"MakhlinInvariants",
		"MakhlinFromWeyl",
		"KakDecompose",
		"KronFactor",
	}
	labels := []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"}
	for _, name := range names {
		start := strings.Index(readme, "\n### `"+name+"`\n")
		if start < 0 {
			t.Errorf("go/README.md: no section for %s", name)
			continue
		}
		section, _, _ := strings.Cut(readme[start+1:], "\n### ")
		for _, label := range labels {
			if !strings.Contains(section, label) {
				t.Errorf("go/README.md: section %s has no %s", name, label)
			}
		}
	}
}
