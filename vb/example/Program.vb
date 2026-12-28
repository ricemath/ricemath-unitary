Imports System
Imports System.Globalization
Imports RiceMath.Unitary

Module Program
    Function Fmt(x As Double) As String
        Return (Math.Round(x, 6) + 0.0).ToString("F6", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim gate As Mat4 = UnitaryLibrary.CanonicalGate(Math.PI / 4, 0, 0)
        Dim weyl As Double() = UnitaryLibrary.WeylCoordinates(gate)
        Console.WriteLine("Weyl coordinates: " & Fmt(weyl(0)) & " " & Fmt(weyl(1)) & " " & Fmt(weyl(2)))
        Console.WriteLine("CNOT count: " & UnitaryLibrary.CnotCount(gate, 0.000000001).ToString(CultureInfo.InvariantCulture))
        Dim angles As EulerAngles = UnitaryLibrary.ZyzAngles(UnitaryLibrary.Ry(Math.PI / 2))
        Console.WriteLine("ZYZ angles: " & Fmt(angles.Theta) & " " & Fmt(angles.Phi) & " " & Fmt(angles.Lambda))
        Try
            UnitaryLibrary.ZyzAngles(New Mat2(New Double(7) {}))
        Catch e As UnitaryException
            Console.WriteLine("Error kind: " & e.Kind.ToString() & ", field: " & e.Field)
        End Try
    End Sub
End Module
