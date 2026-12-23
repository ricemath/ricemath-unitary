// Result and argument types of the library.
namespace RiceMath.Unitary;

/// <summary>Kind of one step of a Weyl chamber reduction.</summary>
public enum ChamberMoveKind
{
    /// <summary>Unused entry.</summary>
    None = 0,

    /// <summary>Shift of axis A by B times pi/2.</summary>
    Shift = 1,

    /// <summary>Swap of the axes A and B.</summary>
    Swap = 2,

    /// <summary>Sign flip of the axes A and B.</summary>
    Flip = 3,
}

/// <summary>One step of a Weyl chamber reduction.</summary>
public readonly record struct ChamberMove(ChamberMoveKind Kind, int A, int B);

/// <summary>A complex number with single precision parts.</summary>
public readonly record struct ComplexF(float Re, float Im);

/// <summary>A 2 by 2 complex matrix: 8 numbers, row-major, each entry as real part then imaginary part.</summary>
public readonly record struct Mat2(double[] ReIm);

/// <summary>A 4 by 4 complex matrix: 32 numbers, row-major, each entry as real part then imaginary part.</summary>
public readonly record struct Mat4(double[] ReIm);

/// <summary>Euler angles and a global phase, all in radians.</summary>
public readonly record struct EulerAngles(double Theta, double Phi, double Lambda, double Phase);

/// <summary>Phases and the 4 by 4 real orthogonal matrix (16 numbers, row-major) of a symmetric unitary.</summary>
public readonly record struct SymmetricEigen(double[] Phases, double[] O);

/// <summary>The reduction of four phases to the Weyl chamber.</summary>
public readonly record struct ChamberReduction(double[] Theta, double[] Raw, double[] C, ChamberMove[] Moves);

/// <summary>A phase and two 2 by 2 factors of a product matrix.</summary>
public readonly record struct LocalFactors(double Phase, Mat2 A, Mat2 B);

/// <summary>The KAK decomposition: phase, local gates before and after, and the three Weyl coordinates.</summary>
public readonly record struct KakDecomposition(double Phase, Mat2 A0, Mat2 A1, double[] C, Mat2 B0, Mat2 B1);

/// <summary>A special unitary matrix and the phase it took out.</summary>
public readonly record struct SpecialUnitaryResult(Mat4 X, double G);

/// <summary>A 2 by 2 complex matrix: 8 numbers, row-major, each entry as real part then imaginary part.</summary>
public readonly record struct Mat2F(float[] ReIm);

/// <summary>A 4 by 4 complex matrix: 32 numbers, row-major, each entry as real part then imaginary part.</summary>
public readonly record struct Mat4F(float[] ReIm);

/// <summary>Euler angles and a global phase, all in radians.</summary>
public readonly record struct EulerAnglesF(float Theta, float Phi, float Lambda, float Phase);

/// <summary>Phases and the 4 by 4 real orthogonal matrix (16 numbers, row-major) of a symmetric unitary.</summary>
public readonly record struct SymmetricEigenF(float[] Phases, float[] O);

/// <summary>The reduction of four phases to the Weyl chamber.</summary>
public readonly record struct ChamberReductionF(float[] Theta, float[] Raw, float[] C, ChamberMove[] Moves);

/// <summary>A phase and two 2 by 2 factors of a product matrix.</summary>
public readonly record struct LocalFactorsF(float Phase, Mat2F A, Mat2F B);

/// <summary>The KAK decomposition: phase, local gates before and after, and the three Weyl coordinates.</summary>
public readonly record struct KakDecompositionF(float Phase, Mat2F A0, Mat2F A1, float[] C, Mat2F B0, Mat2F B1);

/// <summary>A special unitary matrix and the phase it took out.</summary>
public readonly record struct SpecialUnitaryResultF(Mat4F X, float G);
