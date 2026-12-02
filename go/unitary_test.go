package unitary

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Version %q differs from Cargo.toml", Version)
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-unitary-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "u", Reason: "must be finite"}
	none := &NoValueError{Reason: "did not converge"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input u: must be finite"},
		{none, ErrNoValue, ErrInvalidInput, "no value: did not converge"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, nil) || tc.err.Error() != tc.text {
			t.Fatalf("incorrect error contract: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	var gotNone *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", none), &gotNone) || *gotNone != *none {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx", "\t")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 369 || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: unexpected rows or columns", name)
		}
		for i, column := range columns {
			if table.Col(column) != i {
				t.Fatalf("wrong index for %s", column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# only a comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, text := range []string{"0", "-1.25", "nan", "inf", "-inf"} {
		v, ok, err := fixture.Float(text)
		if err != nil || !ok {
			t.Fatalf("Float(%q): %v", text, err)
		}
		if (text == "nan" && !math.IsNaN(v)) || (text == "inf" && !math.IsInf(v, 1)) || (text == "-inf" && !math.IsInf(v, -1)) || (text == "-1.25" && math.Float64bits(v) != math.Float64bits(-1.25)) {
			t.Fatalf("wrong value for %s", text)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing scalar rejected")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid scalar accepted")
	}
}

func TestFixtureLists(t *testing.T) {
	for _, sep := range []string{";", ","} {
		v, err := fixture.Floats("1"+sep+"2", sep)
		if err != nil || !reflect.DeepEqual(v, []float64{1, 2}) {
			t.Fatalf("list parse: %v, %v", v, err)
		}
	}
	if v, err := fixture.Floats("-", ";"); err != nil || len(v) != 0 {
		t.Fatal("missing list rejected")
	}
	for _, text := range []string{"bad", "1;-", ""} {
		if _, err := fixture.Floats(text, ";"); err == nil {
			t.Fatalf("invalid list accepted: %q", text)
		}
	}
}
