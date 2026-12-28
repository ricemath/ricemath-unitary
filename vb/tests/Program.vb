Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Unitary

' A plain program, no test package. It calls the C# assembly from Visual Basic: one function of each form
' (numbers only, Single, array, structure, rejected input) and compares with the data that the C# tests replay.
Module Program
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture
    Private Failures As Integer = 0

    Private Class CheckFailure
        Inherits Exception
        Public Sub New(message As String)
            MyBase.New(message)
        End Sub
    End Class

    Private Sub Expect(ok As Boolean, message As String)
        If Not ok Then
            Throw New CheckFailure(message)
        End If
    End Sub

    Private Function RepoRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_unitary.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            dir = Directory.GetCurrentDirectory()
        End If
        Return dir
    End Function

    Private Function Num(s As String) As Double
        Select Case s
            Case "nan" : Return Double.NaN
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, Inv)
        End Select
    End Function

    Private Function Numbers(s As String) As Double()
        If s = "-" Then
            Return New Double() {}
        End If
        Return s.Split(";"c).Select(AddressOf Num).ToArray()
    End Function

    Private Function ToSingles(a As Double()) As Single()
        Return a.Select(Function(x) CSng(x)).ToArray()
    End Function

    Private Function ToDoubles(a As Single()) As Double()
        Return a.Select(Function(x) CDbl(x)).ToArray()
    End Function

    ' Calls one function of the assembly. Only the forms that the test needs.
    Private Function Call64(fn As String, a As Double()) As Double()
        Select Case fn
            Case "rx"
                Return UnitaryLibrary.Rx(a(0)).ReIm
            Case "weyl_coordinates"
                Return UnitaryLibrary.WeylCoordinates(New Mat4(a))
            Case "zyz_angles"
                Dim r As EulerAngles = UnitaryLibrary.ZyzAngles(New Mat2(a))
                Return New Double() {r.Theta, r.Phi, r.Lambda, r.Phase}
            Case Else
                Throw New CheckFailure("no call for " & fn)
        End Select
    End Function

    Private Function Call32(fn As String, a As Double()) As Double()
        Dim s As Single() = ToSingles(a)
        Select Case fn
            Case "rx"
                Return ToDoubles(UnitaryLibrary.Rx(s(0)).ReIm)
            Case "weyl_coordinates"
                Return ToDoubles(UnitaryLibrary.WeylCoordinates(New Mat4F(s)))
            Case "zyz_angles"
                Dim r As EulerAnglesF = UnitaryLibrary.ZyzAngles(New Mat2F(s))
                Return New Double() {r.Theta, r.Phi, r.Lambda, r.Phase}
            Case Else
                Throw New CheckFailure("no call for " & fn)
        End Select
    End Function

    Private Function ReplayFile(fixture As String, f32 As Boolean) As Integer
        Dim eps As Double = If(f32, Math.Pow(2, -23), Math.Pow(2, -52))
        Dim rows As Integer = 0
        Dim wanted As New HashSet(Of String) From {"rx", "weyl_coordinates", "zyz_angles"}
        For Each line As String In File.ReadLines(Path.Combine(RepoRoot(), fixture))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c As String() = line.Split(vbTab(0))
            If Not wanted.Contains(c(0)) Then
                Continue For
            End If
            Dim label As String = fixture & " " & c(0) & " " & c(2)
            Dim args As Double() = Numbers(c(4))
            rows += 1
            If c(5) <> "-" Then
                Dim want As String() = c(5).Split(":"c)
                Dim threw As Boolean = False
                Try
                    Dim unused As Double() = If(f32, Call32(c(0), args), Call64(c(0), args))
                Catch e As UnitaryException
                    threw = True
                    Dim kind As String = If(want(0) = "NoValue", "NoValue", "InvalidInput")
                    Expect(e.Kind.ToString() = kind, label & ": kind " & e.Kind.ToString() & " not " & kind)
                    Expect(want.Length < 2 OrElse e.Field = want(1), label & ": field " & e.Field & " not " & want(1))
                End Try
                Expect(threw, label & ": no exception")
                Continue For
            End If
            Dim got As Double() = If(f32, Call32(c(0), args), Call64(c(0), args))
            Dim exp As Double() = Numbers(c(6))
            Dim bound As Double = Double.Parse(c(8), Inv) * eps * Num(c(7))
            Expect(got.Length = exp.Length, label & ": shape " & got.Length.ToString(Inv) & " vs " & exp.Length.ToString(Inv))
            For i As Integer = 0 To exp.Length - 1
                Dim same As Boolean = (Double.IsNaN(got(i)) AndAlso Double.IsNaN(exp(i))) OrElse got(i) = exp(i) OrElse Math.Abs(got(i) - exp(i)) <= bound
                Expect(same, label & ": value " & i.ToString(Inv) & " " & got(i).ToString("R", Inv) & " vs " & exp(i).ToString("R", Inv))
            Next
        Next
        Return rows
    End Function

    Private Sub Replay()
        Dim rows As Integer = ReplayFile("tests/fixtures/values.tsv", False) + ReplayFile("tests/fixtures/values_f32.tsv", True)
        Console.WriteLine("  " & rows.ToString(Inv) & " rows agree")
        Expect(rows > 20, "too few rows")
    End Sub

    Private Sub Errors()
        Dim caught As UnitaryException = Nothing
        Try
            UnitaryLibrary.ZyzAngles(New Mat2(New Double(7) {}))
        Catch e As UnitaryException
            caught = e
        End Try
        Expect(caught IsNot Nothing, "no UnitaryException")
        Expect(caught.Kind = UnitaryErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Expect(caught.Field = "u", "field " & caught.Field)
        Expect(caught.Reason.Length > 0, "reason is empty")
        Dim bad As Boolean = False
        Try
            UnitaryLibrary.Rx(Double.NaN)
        Catch e As UnitaryException
            bad = e.Kind = UnitaryErrorKind.InvalidInput AndAlso e.Field = "theta"
        End Try
        Expect(bad, "Rx(NaN) did not give InvalidInput on theta")
        Expect(UnitaryLibrary.Version().Length > 0, "version is empty")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub Page()
        Dim text As String = File.ReadAllText(Path.Combine(RepoRoot(), "vb", "README.md"))
        Dim have As New HashSet(Of String)(GetType(UnitaryLibrary).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim names As New List(Of String)
        Dim section As String = text.Substring(text.IndexOf("## Functions", StringComparison.Ordinal))
        For Each m As Match In Regex.Matches(section, "^### `(\w+)`", RegexOptions.Multiline)
            names.Add(m.Groups(1).Value)
        Next
        Expect(names.Count > 20, "the page lists " & names.Count.ToString(Inv) & " functions")
        For Each n As String In names
            Expect(have.Contains(n), "the page names " & n & ", the assembly has no such method")
        Next
        Console.WriteLine("  " & names.Count.ToString(Inv) & " names on the page")
    End Sub

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("PASS " & name)
        Catch e As Exception
            Failures += 1
            Console.WriteLine("FAIL " & name & ": " & e.Message)
        End Try
    End Sub

    Function Main() As Integer
        Run("replay", AddressOf Replay)
        Run("errors", AddressOf Errors)
        Run("page", AddressOf Page)
        Return If(Failures = 0, 0, 1)
    End Function
End Module
