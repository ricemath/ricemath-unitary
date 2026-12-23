using System.Globalization;

namespace RiceMath.Unitary.Tests;

/// <summary>The program of csharp/README.md. Its output is the block in that page.</summary>
internal static class ExampleCode
{
    internal static void Run(TextWriter output)
    {
        CultureInfo c = CultureInfo.InvariantCulture;
        Mat4 gate = UnitaryLibrary.CanonicalGate(Math.PI / 4, 0, 0);
        double[] weyl = UnitaryLibrary.WeylCoordinates(gate);
        output.WriteLine(string.Create(c, $"Weyl coordinates: {Math.Round(weyl[0], 6) + 0.0:F6} {Math.Round(weyl[1], 6) + 0.0:F6} {Math.Round(weyl[2], 6) + 0.0:F6}"));
        output.WriteLine(string.Create(c, $"CNOT count: {UnitaryLibrary.CnotCount(gate, 1e-9)}"));
        EulerAngles angles = UnitaryLibrary.ZyzAngles(UnitaryLibrary.Ry(Math.PI / 2));
        output.WriteLine(string.Create(c, $"ZYZ angles: {angles.Theta:F6} {angles.Phi:F6} {angles.Lambda:F6}"));
        try
        {
            UnitaryLibrary.ZyzAngles(new Mat2(new double[8]));
        }
        catch (UnitaryException e)
        {
            output.WriteLine($"Error kind: {e.Kind}, field: {e.Field}");
        }
    }
}
