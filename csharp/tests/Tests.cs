using System.Text.RegularExpressions;

namespace RiceMath.Unitary.Tests;

internal static class Tests
{
    private static string Pascal(string n) => string.Concat(n.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool IsFloatForm(System.Reflection.MethodInfo m) =>
        m.GetParameters().Any(p => p.ParameterType.Name.Contains("Single") || p.ParameterType.Name.EndsWith('F') || p.ParameterType.Name.Contains("Single"));

    /// <summary>Each function of the header has a method or an entry in the list of csharp/README.md.</summary>
    internal static void Coverage()
    {
        string header = File.ReadAllText(Dispatch.RepoFile("capi/include/ricemath_unitary.h"));
        string readme = File.ReadAllText(Dispatch.RepoFile("csharp/README.md"));
        var methods = typeof(UnitaryLibrary).GetMethods().Where(m => m.IsStatic && m.DeclaringType == typeof(UnitaryLibrary)).ToList();
        var names = Regex.Matches(header, @"^(?:int32_t|const char \*)(rm_unitary_\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        names.AddRange(Regex.Matches(header, @"^int32_t (rm_unitary_\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value));
        names = names.Distinct().ToList();
        Dispatch.Expect(names.Count > 100, "header parse found " + names.Count + " functions");
        foreach (string n in names)
        {
            string bare = n["rm_unitary_".Length..];
            bool f32 = bare.EndsWith("_f32", StringComparison.Ordinal);
            string method = Pascal(f32 ? bare[..^4] : bare);
            bool has = methods.Any(m => m.Name == method && IsFloatForm(m) == f32);
            bool listed = readme.Contains($"`{n}`", StringComparison.Ordinal);
            Dispatch.Expect(has || listed, $"{n} has no C# method {method} and no entry in csharp/README.md");
        }
    }

    internal static void Replay()
    {
        int rows;
        try
        {
            rows = ReplayFile("tests/fixtures/values.tsv", false) + ReplayFile("tests/fixtures/values_f32.tsv", true);
        }
        catch (Exception e) when (e is not TestFailure)
        {
            throw new TestFailure($"{Current}: {e.Message}");
        }

        Console.WriteLine($"  {rows} rows agree");
        Dispatch.Expect(rows > 300, "too few rows");
    }

    private static double[] Observe(string name, double[] raw)
    {
        switch (name)
        {
            case "symmetric_unitary_eigen":
                return raw[..4];
            case "weyl_chamber":
                return raw[7..10];
            case "kak_decompose":
                return raw[17..20];
            case "kron_factor":
                return new[] { 1, 3, 9, 11 }.Select(j => Math.Sqrt((raw[j] * raw[j]) + (raw[j + 1] * raw[j + 1]))).ToArray();
            default:
                return raw;
        }
    }

    private static string Current = string.Empty;

    private static int ReplayFile(string file, bool f32)
    {
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        int rows = 0;
        foreach (string line in File.ReadLines(Dispatch.RepoFile(file)))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string label = $"{file} {c[0]} {c[2]}";
            double[] ints = Dispatch.Numbers(c[3]);
            int d = ints.Length > 0 ? (int)ints[0] : 0;
            double[] args = Dispatch.Numbers(c[4]);
            rows++;
            Current = label;
            if (c[5] != "-")
            {
                string[] want = c[5].Split(':');
                try
                {
                    _ = f32 ? Dispatch.Call32(c[0], args, d) : Dispatch.Call64(c[0], args, d);
                }
                catch (UnitaryException e)
                {
                    string kind = want[0] == "NoValue" ? "NoValue" : "InvalidInput";
                    Dispatch.Expect(e.Kind.ToString() == kind, $"{label}: kind {e.Kind} not {kind}");
                    Dispatch.Expect(want.Length < 2 || e.Field == want[1], $"{label}: field {e.Field} not {want.ElementAtOrDefault(1)}");
                    continue;
                }

                throw new TestFailure($"{label}: no exception");
            }

            double[] got = Observe(c[0], f32 ? Dispatch.Call32(c[0], args, d) : Dispatch.Call64(c[0], args, d));
            double[] exp = Dispatch.Numbers(c[6]);
            double bound = double.Parse(c[8], System.Globalization.CultureInfo.InvariantCulture) * eps * Dispatch.Num(c[7]);
            Dispatch.Expect(got.Length == exp.Length, $"{label}: shape {got.Length} vs {exp.Length}");
            for (int i = 0; i < exp.Length; i++)
            {
                bool same = (double.IsNaN(got[i]) && double.IsNaN(exp[i])) || got[i] == exp[i] || Math.Abs(got[i] - exp[i]) <= bound;
                Dispatch.Expect(same, $"{label}: value {i} {got[i]} vs {exp[i]}");
            }
        }

        return rows;
    }

    internal static void Errors()
    {
        var e = Assert<UnitaryException>(() => UnitaryLibrary.ZyzAngles(new Mat2(new double[8])));
        Dispatch.Expect(e.Kind == UnitaryErrorKind.InvalidInput && e.Field == "u", $"kind {e.Kind} field {e.Field}");
        Dispatch.Expect(e.Reason.Length > 0 && e.Position == 0, "reason or position missing");
        var e2 = Assert<UnitaryException>(() => UnitaryLibrary.UnitarityDefect(17, new double[2 * 289]));
        Dispatch.Expect(e2.Kind == UnitaryErrorKind.InvalidInput, "dimension 17 kind " + e2.Kind);
        var e3 = Assert<UnitaryException>(() => UnitaryLibrary.UnitarityDefect(2, new double[6]));
        Dispatch.Expect(e3.Kind == UnitaryErrorKind.InvalidInput, "length kind " + e3.Kind);
        Assert<ArgumentException>(() => UnitaryLibrary.WeylChamber(new double[3]));
        Assert<ArgumentException>(() => UnitaryLibrary.Kron(new Mat2(new double[3]), new Mat2(new double[8])));
        Dispatch.Expect(UnitaryLibrary.Version().Length > 0, "version is empty");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new TestFailure("no " + typeof(T).Name);
    }

    internal static void Threads()
    {
        double[] one = Dispatch.Flat(UnitaryLibrary.KakDecompose(UnitaryLibrary.CanonicalGate(0.3, 0.2, 0.1)));
        var errors = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 300; i++)
            {
                double[] r = Dispatch.Flat(UnitaryLibrary.KakDecompose(UnitaryLibrary.CanonicalGate(0.3, 0.2, 0.1)));
                if (!r.SequenceEqual(one))
                {
                    lock (errors)
                    {
                        errors.Add($"thread {t} differs");
                    }

                    return;
                }

                try
                {
                    UnitaryLibrary.ZyzAngles(new Mat2(new double[8]));
                    lock (errors)
                    {
                        errors.Add($"thread {t}: no error");
                    }
                }
                catch (UnitaryException)
                {
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Dispatch.Expect(errors.Count == 0, string.Join("; ", errors));
    }

    internal static void Example()
    {
        var w = new StringWriter { NewLine = "\n" };
        ExampleCode.Run(w);
        string readme = File.ReadAllText(Dispatch.RepoFile("csharp/README.md"));
        Match m = Regex.Match(readme, "<!-- expected output of csharp/tests/ExampleCode.cs -->\n```text\n(.*?)```", RegexOptions.Singleline);
        Dispatch.Expect(m.Success, "README has no expected output block");
        Dispatch.Expect(m.Groups[1].Value == w.ToString(), $"README output differs:\n{w}");
    }
}
