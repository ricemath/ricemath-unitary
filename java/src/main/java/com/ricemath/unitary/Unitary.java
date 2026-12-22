package com.ricemath.unitary;

import java.util.List;
import java.util.Objects;
/**
 * Quantum gate functions of the ricemath-unitary C library.
 *
 * <p>A matrix is a flat array of real and imaginary parts, row by row. Every function has a
 * {@code double} form and a {@code float} form. Angles are in radians. A call that the library
 * rejects throws {@link UnitaryException}. All methods may be called from many threads.
 */
public final class Unitary {
  private Unitary() {}

  /**
   * Tells the version of the C library.
   *
   * @return the version text
   */
  public static String version() {
    return Native.version();
  }

  /**
   * A 2 by 2 complex matrix.
   *
   * @param data 8 numbers: real and imaginary part of each entry, row by row
   */
  public record Mat2(double[] data) {
    /**
     * Checks the length of the data.
     *
     * @param data the numbers of the matrix
     */
    public Mat2 {
      Objects.requireNonNull(data, "data");
      if (data.length != 8) {
        throw new IllegalArgumentException("Mat2 needs 8 numbers, got " + data.length);
      }
      data = data.clone();
    }

    /**
     * Gives the real part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the real part
     */
    public double re(int row, int col) {
      return data[2 * (row * 2 + col)];
    }

    /**
     * Gives the imaginary part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the imaginary part
     */
    public double im(int row, int col) {
      return data[2 * (row * 2 + col) + 1];
    }
  }

  /**
   * A 4 by 4 complex matrix.
   *
   * @param data 32 numbers: real and imaginary part of each entry, row by row
   */
  public record Mat4(double[] data) {
    /**
     * Checks the length of the data.
     *
     * @param data the numbers of the matrix
     */
    public Mat4 {
      Objects.requireNonNull(data, "data");
      if (data.length != 32) {
        throw new IllegalArgumentException("Mat4 needs 32 numbers, got " + data.length);
      }
      data = data.clone();
    }

    /**
     * Gives the real part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the real part
     */
    public double re(int row, int col) {
      return data[2 * (row * 4 + col)];
    }

    /**
     * Gives the imaginary part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the imaginary part
     */
    public double im(int row, int col) {
      return data[2 * (row * 4 + col) + 1];
    }
  }

  /**
   * A complex number.
   *
   * @param re the real part
   * @param im the imaginary part
   */
  public record Complex(double re, double im) {}

  /**
   * Euler angles of a one-qubit gate, in radians.
   *
   * @param theta the middle angle
   * @param phi the first angle
   * @param lambda the last angle
   * @param phase the global phase
   */
  public record EulerAngles(double theta, double phi, double lambda, double phase) {}

  /**
   * Phases and eigenvectors of a symmetric unitary matrix.
   *
   * @param phases four phases in radians
   * @param o the real eigenvector matrix, 16 numbers, row by row
   */
  public record SymmetricEigen(double[] phases, double[] o) {}

  /**
   * A gate of determinant one and a global phase.
   *
   * @param x the gate of determinant one
   * @param g the global phase in radians
   */
  public record SpecialUnitary(Mat4 x, double g) {}

  /**
   * The two one-qubit factors of a product gate.
   *
   * @param phase the global phase in radians
   * @param a the factor on the first qubit
   * @param b the factor on the second qubit
   */
  public record LocalFactors(double phase, Mat2 a, Mat2 b) {}

  /**
   * The KAK parts of a two-qubit gate.
   *
   * @param phase the global phase in radians
   * @param a0 the gate after, on the first qubit
   * @param a1 the gate after, on the second qubit
   * @param c three canonical coordinates
   * @param b0 the gate before, on the first qubit
   * @param b1 the gate before, on the second qubit
   */
  public record KakDecomposition(double phase, Mat2 a0, Mat2 a1, double[] c, Mat2 b0, Mat2 b1) {}

  /**
   * A 2 by 2 complex matrix.
   *
   * @param data 8 numbers: real and imaginary part of each entry, row by row
   */
  public record Mat2F(float[] data) {
    /**
     * Checks the length of the data.
     *
     * @param data the numbers of the matrix
     */
    public Mat2F {
      Objects.requireNonNull(data, "data");
      if (data.length != 8) {
        throw new IllegalArgumentException("Mat2 needs 8 numbers, got " + data.length);
      }
      data = data.clone();
    }

    /**
     * Gives the real part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the real part
     */
    public float re(int row, int col) {
      return data[2 * (row * 2 + col)];
    }

    /**
     * Gives the imaginary part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the imaginary part
     */
    public float im(int row, int col) {
      return data[2 * (row * 2 + col) + 1];
    }
  }

  /**
   * A 4 by 4 complex matrix.
   *
   * @param data 32 numbers: real and imaginary part of each entry, row by row
   */
  public record Mat4F(float[] data) {
    /**
     * Checks the length of the data.
     *
     * @param data the numbers of the matrix
     */
    public Mat4F {
      Objects.requireNonNull(data, "data");
      if (data.length != 32) {
        throw new IllegalArgumentException("Mat4 needs 32 numbers, got " + data.length);
      }
      data = data.clone();
    }

    /**
     * Gives the real part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the real part
     */
    public float re(int row, int col) {
      return data[2 * (row * 4 + col)];
    }

    /**
     * Gives the imaginary part of one entry.
     *
     * @param row the row, from 0
     * @param col the column, from 0
     * @return the imaginary part
     */
    public float im(int row, int col) {
      return data[2 * (row * 4 + col) + 1];
    }
  }

  /**
   * A complex number.
   *
   * @param re the real part
   * @param im the imaginary part
   */
  public record ComplexF(float re, float im) {}

  /**
   * Euler angles of a one-qubit gate, in radians.
   *
   * @param theta the middle angle
   * @param phi the first angle
   * @param lambda the last angle
   * @param phase the global phase
   */
  public record EulerAnglesF(float theta, float phi, float lambda, float phase) {}

  /**
   * Phases and eigenvectors of a symmetric unitary matrix.
   *
   * @param phases four phases in radians
   * @param o the real eigenvector matrix, 16 numbers, row by row
   */
  public record SymmetricEigenF(float[] phases, float[] o) {}

  /**
   * A gate of determinant one and a global phase.
   *
   * @param x the gate of determinant one
   * @param g the global phase in radians
   */
  public record SpecialUnitaryF(Mat4F x, float g) {}

  /**
   * The two one-qubit factors of a product gate.
   *
   * @param phase the global phase in radians
   * @param a the factor on the first qubit
   * @param b the factor on the second qubit
   */
  public record LocalFactorsF(float phase, Mat2F a, Mat2F b) {}

  /**
   * The KAK parts of a two-qubit gate.
   *
   * @param phase the global phase in radians
   * @param a0 the gate after, on the first qubit
   * @param a1 the gate after, on the second qubit
   * @param c three canonical coordinates
   * @param b0 the gate before, on the first qubit
   * @param b1 the gate before, on the second qubit
   */
  public record KakDecompositionF(float phase, Mat2F a0, Mat2F a1, float[] c, Mat2F b0, Mat2F b1) {}

  /**
   * One step of a reduction into the Weyl chamber.
   *
   * @param kind 1 shift, 2 swap, 3 flip signs
   * @param a the first index
   * @param b the second index, or the shift count
   */
  public record ChamberMove(int kind, int a, int b) {}

  /**
   * The result of the reduction into the Weyl chamber.
   *
   * @param theta the four input phases
   * @param raw the coordinates before the last step
   * @param c the three Weyl coordinates
   * @param moves the steps that were taken
   */
  public record ChamberReduction(double[] theta, double[] raw, double[] c, List<ChamberMove> moves) {}

  /**
   * The result of the reduction into the Weyl chamber.
   *
   * @param theta the four input phases
   * @param raw the coordinates before the last step
   * @param c the three Weyl coordinates
   * @param moves the steps that were taken
   */
  public record ChamberReductionF(float[] theta, float[] raw, float[] c, List<ChamberMove> moves) {}

  private static EulerAngles euler(double[] v) {
    return new EulerAngles(v[0], v[1], v[2], v[3]);
  }

  private static SymmetricEigen eigen(double[] v) {
    return new SymmetricEigen(java.util.Arrays.copyOfRange(v, 0, 4), java.util.Arrays.copyOfRange(v, 4, 20));
  }

  private static LocalFactors local(double[] v) {
    return new LocalFactors(v[0], new Mat2(java.util.Arrays.copyOfRange(v, 1, 9)),
        new Mat2(java.util.Arrays.copyOfRange(v, 9, 17)));
  }

  private static KakDecomposition kak(double[] v) {
    return new KakDecomposition(v[0], new Mat2(java.util.Arrays.copyOfRange(v, 1, 9)),
        new Mat2(java.util.Arrays.copyOfRange(v, 9, 17)), java.util.Arrays.copyOfRange(v, 17, 20),
        new Mat2(java.util.Arrays.copyOfRange(v, 20, 28)), new Mat2(java.util.Arrays.copyOfRange(v, 28, 36)));
  }

  private static ChamberReduction chamber(byte[] raw) {
    java.nio.ByteBuffer b = java.nio.ByteBuffer.wrap(raw).order(java.nio.ByteOrder.nativeOrder());
    double[] theta = new double[4];
    double[] r = new double[3];
    double[] c = new double[3];
    int size = 8;
    for (int i = 0; i < 4; i++) {
      theta[i] = b.getDouble(i * size);
    }
    for (int i = 0; i < 3; i++) {
      r[i] = b.getDouble((4 + i) * size);
      c[i] = b.getDouble((7 + i) * size);
    }
    int at = 10 * size;
    int count = b.getInt(at + 120);
    List<ChamberMove> moves = new java.util.ArrayList<>();
    for (int i = 0; i < count && i < 10; i++) {
      moves.add(new ChamberMove(b.getInt(at + 12 * i), b.getInt(at + 12 * i + 4), b.getInt(at + 12 * i + 8)));
    }
    return new ChamberReduction(theta, r, c, List.copyOf(moves));
  }

  private static EulerAnglesF eulerF(float[] v) {
    return new EulerAnglesF(v[0], v[1], v[2], v[3]);
  }

  private static SymmetricEigenF eigenF(float[] v) {
    return new SymmetricEigenF(java.util.Arrays.copyOfRange(v, 0, 4), java.util.Arrays.copyOfRange(v, 4, 20));
  }

  private static LocalFactorsF localF(float[] v) {
    return new LocalFactorsF(v[0], new Mat2F(java.util.Arrays.copyOfRange(v, 1, 9)),
        new Mat2F(java.util.Arrays.copyOfRange(v, 9, 17)));
  }

  private static KakDecompositionF kakF(float[] v) {
    return new KakDecompositionF(v[0], new Mat2F(java.util.Arrays.copyOfRange(v, 1, 9)),
        new Mat2F(java.util.Arrays.copyOfRange(v, 9, 17)), java.util.Arrays.copyOfRange(v, 17, 20),
        new Mat2F(java.util.Arrays.copyOfRange(v, 20, 28)), new Mat2F(java.util.Arrays.copyOfRange(v, 28, 36)));
  }

  private static ChamberReductionF chamberF(byte[] raw) {
    java.nio.ByteBuffer b = java.nio.ByteBuffer.wrap(raw).order(java.nio.ByteOrder.nativeOrder());
    float[] theta = new float[4];
    float[] r = new float[3];
    float[] c = new float[3];
    int size = 4;
    for (int i = 0; i < 4; i++) {
      theta[i] = b.getFloat(i * size);
    }
    for (int i = 0; i < 3; i++) {
      r[i] = b.getFloat((4 + i) * size);
      c[i] = b.getFloat((7 + i) * size);
    }
    int at = 10 * size;
    int count = b.getInt(at + 120);
    List<ChamberMove> moves = new java.util.ArrayList<>();
    for (int i = 0; i < count && i < 10; i++) {
      moves.add(new ChamberMove(b.getInt(at + 12 * i), b.getInt(at + 12 * i + 4), b.getInt(at + 12 * i + 8)));
    }
    return new ChamberReductionF(theta, r, c, List.copyOf(moves));
  }

  /**
   * Builds the gate that turns one qubit about the X axis.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2 rx(double theta) {
    Object[] o = Native.call("rx", false, theta, Native.Out.f(8));
    return new Mat2((double[]) o[0]);
  }

  /**
   * Builds the gate that turns one qubit about the X axis.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2F rx(float theta) {
    Object[] o = Native.call("rx", true, theta, Native.Out.f(8));
    return new Mat2F((float[]) o[0]);
  }

  /**
   * Builds the gate that turns one qubit about the Y axis.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2 ry(double theta) {
    Object[] o = Native.call("ry", false, theta, Native.Out.f(8));
    return new Mat2((double[]) o[0]);
  }

  /**
   * Builds the gate that turns one qubit about the Y axis.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2F ry(float theta) {
    Object[] o = Native.call("ry", true, theta, Native.Out.f(8));
    return new Mat2F((float[]) o[0]);
  }

  /**
   * Builds the gate that turns one qubit about the Z axis.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2 rz(double theta) {
    Object[] o = Native.call("rz", false, theta, Native.Out.f(8));
    return new Mat2((double[]) o[0]);
  }

  /**
   * Builds the gate that turns one qubit about the Z axis.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2F rz(float theta) {
    Object[] o = Native.call("rz", true, theta, Native.Out.f(8));
    return new Mat2F((float[]) o[0]);
  }

  /**
   * Builds the general one-qubit gate U3 from three angles.
   *
   * @param theta angle in radians
   * @param phi angle in radians
   * @param lambda angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2 u3(double theta, double phi, double lambda) {
    Object[] o = Native.call("u3", false, theta, phi, lambda, Native.Out.f(8));
    return new Mat2((double[]) o[0]);
  }

  /**
   * Builds the general one-qubit gate U3 from three angles.
   *
   * @param theta angle in radians
   * @param phi angle in radians
   * @param lambda angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat2F u3(float theta, float phi, float lambda) {
    Object[] o = Native.call("u3", true, theta, phi, lambda, Native.Out.f(8));
    return new Mat2F((float[]) o[0]);
  }

  /**
   * Builds the two-qubit gate of three canonical coordinates.
   *
   * @param a angle in radians
   * @param b angle in radians
   * @param c angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 canonicalGate(double a, double b, double c) {
    Object[] o = Native.call("canonical_gate", false, a, b, c, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the two-qubit gate of three canonical coordinates.
   *
   * @param a angle in radians
   * @param b angle in radians
   * @param c angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F canonicalGate(float a, float b, float c) {
    Object[] o = Native.call("canonical_gate", true, a, b, c, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that applies a to the first qubit and b to the second.
   *
   * @param a a 2 by 2 matrix
   * @param b a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 kron(Mat2 a, Mat2 b) {
    Object[] o = Native.call("kron", false, a.data(), b.data(), Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that applies a to the first qubit and b to the second.
   *
   * @param a a 2 by 2 matrix
   * @param b a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F kron(Mat2F a, Mat2F b) {
    Object[] o = Native.call("kron", true, a.data(), b.data(), Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Finds the Z-Y-Z Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAngles zyzAngles(Mat2 u) {
    Object[] o = Native.call("zyz_angles", false, u.data(), Native.Out.f(4));
    return euler((double[]) o[0]);
  }

  /**
   * Finds the Z-Y-Z Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAnglesF zyzAngles(Mat2F u) {
    Object[] o = Native.call("zyz_angles", true, u.data(), Native.Out.f(4));
    return eulerF((float[]) o[0]);
  }

  /**
   * Finds the U3 angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAngles u3Angles(Mat2 u) {
    Object[] o = Native.call("u3_angles", false, u.data(), Native.Out.f(4));
    return euler((double[]) o[0]);
  }

  /**
   * Finds the U3 angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAnglesF u3Angles(Mat2F u) {
    Object[] o = Native.call("u3_angles", true, u.data(), Native.Out.f(4));
    return eulerF((float[]) o[0]);
  }

  /**
   * Finds the Z-X-Z Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAngles zxzAngles(Mat2 u) {
    Object[] o = Native.call("zxz_angles", false, u.data(), Native.Out.f(4));
    return euler((double[]) o[0]);
  }

  /**
   * Finds the Z-X-Z Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAnglesF zxzAngles(Mat2F u) {
    Object[] o = Native.call("zxz_angles", true, u.data(), Native.Out.f(4));
    return eulerF((float[]) o[0]);
  }

  /**
   * Finds the X-Y-X Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAngles xyxAngles(Mat2 u) {
    Object[] o = Native.call("xyx_angles", false, u.data(), Native.Out.f(4));
    return euler((double[]) o[0]);
  }

  /**
   * Finds the X-Y-X Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAnglesF xyxAngles(Mat2F u) {
    Object[] o = Native.call("xyx_angles", true, u.data(), Native.Out.f(4));
    return eulerF((float[]) o[0]);
  }

  /**
   * Finds the X-Z-X Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAngles xzxAngles(Mat2 u) {
    Object[] o = Native.call("xzx_angles", false, u.data(), Native.Out.f(4));
    return euler((double[]) o[0]);
  }

  /**
   * Finds the X-Z-X Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAnglesF xzxAngles(Mat2F u) {
    Object[] o = Native.call("xzx_angles", true, u.data(), Native.Out.f(4));
    return eulerF((float[]) o[0]);
  }

  /**
   * Finds the Y-Z-Y Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAngles yzyAngles(Mat2 u) {
    Object[] o = Native.call("yzy_angles", false, u.data(), Native.Out.f(4));
    return euler((double[]) o[0]);
  }

  /**
   * Finds the Y-Z-Y Euler angles of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static EulerAnglesF yzyAngles(Mat2F u) {
    Object[] o = Native.call("yzy_angles", true, u.data(), Native.Out.f(4));
    return eulerF((float[]) o[0]);
  }

  /**
   * Finds the four angles of the Z and square-root-of-X form of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] zsxAngles(Mat2 u) {
    Object[] o = Native.call("zsx_angles", false, u.data(), Native.Out.f(4));
    return (double[]) o[0];
  }

  /**
   * Finds the four angles of the Z and square-root-of-X form of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] zsxAngles(Mat2F u) {
    Object[] o = Native.call("zsx_angles", true, u.data(), Native.Out.f(4));
    return (float[]) o[0];
  }

  /**
   * Finds the four angles of the phase and square-root-of-X form of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] psxAngles(Mat2 u) {
    Object[] o = Native.call("psx_angles", false, u.data(), Native.Out.f(4));
    return (double[]) o[0];
  }

  /**
   * Finds the four angles of the phase and square-root-of-X form of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] psxAngles(Mat2F u) {
    Object[] o = Native.call("psx_angles", true, u.data(), Native.Out.f(4));
    return (float[]) o[0];
  }

  /**
   * Moves a two-qubit gate into the magic basis.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 magicBasis(Mat4 u) {
    Object[] o = Native.call("magic_basis", false, u.data(), Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Moves a two-qubit gate into the magic basis.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F magicBasis(Mat4F u) {
    Object[] o = Native.call("magic_basis", true, u.data(), Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Moves a two-qubit gate from the magic basis back to the standard basis.
   *
   * @param y a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 fromMagicBasis(Mat4 y) {
    Object[] o = Native.call("from_magic_basis", false, y.data(), Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Moves a two-qubit gate from the magic basis back to the standard basis.
   *
   * @param y a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F fromMagicBasis(Mat4F y) {
    Object[] o = Native.call("from_magic_basis", true, y.data(), Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Finds the phases and real eigenvectors of a symmetric unitary 4 by 4 matrix.
   *
   * @param m a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static SymmetricEigen symmetricUnitaryEigen(Mat4 m) {
    Object[] o = Native.call("symmetric_unitary_eigen", false, m.data(), Native.Out.f(20));
    return eigen((double[]) o[0]);
  }

  /**
   * Finds the phases and real eigenvectors of a symmetric unitary 4 by 4 matrix.
   *
   * @param m a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static SymmetricEigenF symmetricUnitaryEigen(Mat4F m) {
    Object[] o = Native.call("symmetric_unitary_eigen", true, m.data(), Native.Out.f(20));
    return eigenF((float[]) o[0]);
  }

  /**
   * Reduces four phases into the Weyl chamber.
   *
   * @param phases four numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static ChamberReduction weylChamber(double[] phases) {
    Native.length(phases, 4, "phases");
    Object[] o = Native.call("weyl_chamber", false, phases, Native.Out.raw(208));
    return chamber((byte[]) o[0]);
  }

  /**
   * Reduces four phases into the Weyl chamber.
   *
   * @param phases four numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static ChamberReductionF weylChamber(float[] phases) {
    Native.length(phases, 4, "phases");
    Object[] o = Native.call("weyl_chamber", true, phases, Native.Out.raw(208));
    return chamberF((byte[]) o[0]);
  }

  /**
   * Finds the three Weyl coordinates of a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] weylCoordinates(Mat4 u) {
    Object[] o = Native.call("weyl_coordinates", false, u.data(), Native.Out.f(3));
    return (double[]) o[0];
  }

  /**
   * Finds the three Weyl coordinates of a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] weylCoordinates(Mat4F u) {
    Object[] o = Native.call("weyl_coordinates", true, u.data(), Native.Out.f(3));
    return (float[]) o[0];
  }

  /**
   * Finds the three Makhlin invariants (real and imaginary part of G1, then G2).
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] makhlinInvariants(Mat4 u) {
    Object[] o = Native.call("makhlin_invariants", false, u.data(), Native.Out.f(3));
    return (double[]) o[0];
  }

  /**
   * Finds the three Makhlin invariants (real and imaginary part of G1, then G2).
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] makhlinInvariants(Mat4F u) {
    Object[] o = Native.call("makhlin_invariants", true, u.data(), Native.Out.f(3));
    return (float[]) o[0];
  }

  /**
   * Finds the Makhlin invariants from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] makhlinFromWeyl(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("makhlin_from_weyl", false, c, Native.Out.f(3));
    return (double[]) o[0];
  }

  /**
   * Finds the Makhlin invariants from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] makhlinFromWeyl(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("makhlin_from_weyl", true, c, Native.Out.f(3));
    return (float[]) o[0];
  }

  /**
   * Splits a two-qubit gate into local gates and canonical coordinates (KAK).
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static KakDecomposition kakDecompose(Mat4 u) {
    Object[] o = Native.call("kak_decompose", false, u.data(), Native.Out.f(36));
    return kak((double[]) o[0]);
  }

  /**
   * Splits a two-qubit gate into local gates and canonical coordinates (KAK).
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static KakDecompositionF kakDecompose(Mat4F u) {
    Object[] o = Native.call("kak_decompose", true, u.data(), Native.Out.f(36));
    return kakF((float[]) o[0]);
  }

  /**
   * Splits a two-qubit gate that is a product of two one-qubit gates into its factors.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static LocalFactors kronFactor(Mat4 u) {
    Object[] o = Native.call("kron_factor", false, u.data(), Native.Out.f(17));
    return local((double[]) o[0]);
  }

  /**
   * Splits a two-qubit gate that is a product of two one-qubit gates into its factors.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static LocalFactorsF kronFactor(Mat4F u) {
    Object[] o = Native.call("kron_factor", true, u.data(), Native.Out.f(17));
    return localF((float[]) o[0]);
  }

  /**
   * Measures how far a d by d matrix is from unitary.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double unitarityDefect(int d, double[] u) {
    Native.complexLength(u, "u");
    Object[] o = Native.call("unitarity_defect", false, (long) d, u, (long) (u.length / 2), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Measures how far a d by d matrix is from unitary.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float unitarityDefect(int d, float[] u) {
    Native.complexLength(u, "u");
    Object[] o = Native.call("unitarity_defect", true, (long) d, u, (long) (u.length / 2), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the trace overlap of two d by d matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Complex traceOverlap(int d, double[] u, double[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("trace_overlap", false, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(2));
    return new Complex(((double[]) o[0])[0], ((double[]) o[0])[1]);
  }

  /**
   * Finds the trace overlap of two d by d matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static ComplexF traceOverlap(int d, float[] u, float[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("trace_overlap", true, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(2));
    return new ComplexF(((float[]) o[0])[0], ((float[]) o[0])[1]);
  }

  /**
   * Finds the process fidelity of two d by d unitary matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double processFidelity(int d, double[] u, double[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("process_fidelity", false, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the process fidelity of two d by d unitary matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float processFidelity(int d, float[] u, float[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("process_fidelity", true, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the average gate fidelity of two d by d unitary matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double averageGateFidelity(int d, double[] u, double[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("average_gate_fidelity", false, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the average gate fidelity of two d by d unitary matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float averageGateFidelity(int d, float[] u, float[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("average_gate_fidelity", true, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds one minus the average gate fidelity of two d by d unitary matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double averageGateInfidelity(int d, double[] u, double[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("average_gate_infidelity", false, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds one minus the average gate fidelity of two d by d unitary matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float averageGateInfidelity(int d, float[] u, float[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("average_gate_infidelity", true, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the Frobenius distance of two d by d matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double frobeniusDistance(int d, double[] u, double[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("frobenius_distance", false, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the Frobenius distance of two d by d matrices.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float frobeniusDistance(int d, float[] u, float[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("frobenius_distance", true, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the distance of two d by d matrices when a global phase is ignored.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double phaseInvariantDistance(int d, double[] u, double[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("phase_invariant_distance", false, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the distance of two d by d matrices when a global phase is ignored.
   *
   * @param d the dimension, 1 to 16
   * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
   * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float phaseInvariantDistance(int d, float[] u, float[] v) {
    Native.complexLength(u, "u");
    Native.complexLength(v, "v");
    Object[] o = Native.call("phase_invariant_distance", true, (long) d, u, (long) (u.length / 2), v, (long) (v.length / 2), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Splits a two-qubit gate into a gate of determinant one and a global phase.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static SpecialUnitary specialUnitary(Mat4 u) {
    Object[] o = Native.call("special_unitary", false, u.data(), Native.Out.f(32), Native.Out.f(1));
    return new SpecialUnitary(new Mat4((double[]) o[0]), ((double[]) o[1])[0]);
  }

  /**
   * Splits a two-qubit gate into a gate of determinant one and a global phase.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static SpecialUnitaryF specialUnitary(Mat4F u) {
    Object[] o = Native.call("special_unitary", true, u.data(), Native.Out.f(32), Native.Out.f(1));
    return new SpecialUnitaryF(new Mat4F((float[]) o[0]), ((float[]) o[1])[0]);
  }

  /**
   * Builds the two-qubit gate that turns about X on both qubits.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 rxx(double theta) {
    Object[] o = Native.call("rxx", false, theta, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that turns about X on both qubits.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F rxx(float theta) {
    Object[] o = Native.call("rxx", true, theta, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that turns about Y on both qubits.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 ryy(double theta) {
    Object[] o = Native.call("ryy", false, theta, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that turns about Y on both qubits.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F ryy(float theta) {
    Object[] o = Native.call("ryy", true, theta, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that turns about Z on both qubits.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 rzz(double theta) {
    Object[] o = Native.call("rzz", false, theta, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the two-qubit gate that turns about Z on both qubits.
   *
   * @param theta angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F rzz(float theta) {
    Object[] o = Native.call("rzz", true, theta, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Builds the controlled-phase gate.
   *
   * @param phi angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 cphase(double phi) {
    Object[] o = Native.call("cphase", false, phi, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the controlled-phase gate.
   *
   * @param phi angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F cphase(float phi) {
    Object[] o = Native.call("cphase", true, phi, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Builds the fSim gate.
   *
   * @param theta angle in radians
   * @param phi angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 fsim(double theta, double phi) {
    Object[] o = Native.call("fsim", false, theta, phi, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the fSim gate.
   *
   * @param theta angle in radians
   * @param phi angle in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F fsim(float theta, float phi) {
    Object[] o = Native.call("fsim", true, theta, phi, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Builds the controlled version of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 controlled(Mat2 u) {
    Object[] o = Native.call("controlled", false, u.data(), Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the controlled version of a one-qubit gate.
   *
   * @param u a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F controlled(Mat2F u) {
    Object[] o = Native.call("controlled", true, u.data(), Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Finds the entangling power from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double entanglingPowerFromWeyl(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("entangling_power_from_weyl", false, c, Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the entangling power from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float entanglingPowerFromWeyl(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("entangling_power_from_weyl", true, c, Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the entangling power of a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double entanglingPower(Mat4 u) {
    Object[] o = Native.call("entangling_power", false, u.data(), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the entangling power of a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float entanglingPower(Mat4F u) {
    Object[] o = Native.call("entangling_power", true, u.data(), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Tells whether two two-qubit gates differ only by one-qubit gates.
   *
   * @param u a 4 by 4 matrix
   * @param v a 4 by 4 matrix
   * @param tol the tolerance, at least 0
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static boolean locallyEquivalent(Mat4 u, Mat4 v, double tol) {
    Object[] o = Native.call("locally_equivalent", false, u.data(), v.data(), tol, Native.Out.i32());
    return ((int[]) o[0])[0] != 0;
  }

  /**
   * Tells whether two two-qubit gates differ only by one-qubit gates.
   *
   * @param u a 4 by 4 matrix
   * @param v a 4 by 4 matrix
   * @param tol the tolerance, at least 0
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static boolean locallyEquivalent(Mat4F u, Mat4F v, float tol) {
    Object[] o = Native.call("locally_equivalent", true, u.data(), v.data(), tol, Native.Out.i32());
    return ((int[]) o[0])[0] != 0;
  }

  /**
   * Finds the four operator Schmidt coefficients from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] operatorSchmidtFromWeyl(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("operator_schmidt_from_weyl", false, c, Native.Out.f(4));
    return (double[]) o[0];
  }

  /**
   * Finds the four operator Schmidt coefficients from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] operatorSchmidtFromWeyl(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("operator_schmidt_from_weyl", true, c, Native.Out.f(4));
    return (float[]) o[0];
  }

  /**
   * Finds the operator entanglement from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double operatorEntanglementFromWeyl(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("operator_entanglement_from_weyl", false, c, Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the operator entanglement from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float operatorEntanglementFromWeyl(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("operator_entanglement_from_weyl", true, c, Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the operator entanglement of a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double operatorEntanglement(Mat4 u) {
    Object[] o = Native.call("operator_entanglement", false, u.data(), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the operator entanglement of a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float operatorEntanglement(Mat4F u) {
    Object[] o = Native.call("operator_entanglement", true, u.data(), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the diamond distance of two one-qubit gates.
   *
   * @param u a 2 by 2 matrix
   * @param v a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double diamondDistanceOneQubit(Mat2 u, Mat2 v) {
    Object[] o = Native.call("diamond_distance_one_qubit", false, u.data(), v.data(), Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the diamond distance of two one-qubit gates.
   *
   * @param u a 2 by 2 matrix
   * @param v a 2 by 2 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float diamondDistanceOneQubit(Mat2F u, Mat2F v) {
    Object[] o = Native.call("diamond_distance_one_qubit", true, u.data(), v.data(), Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the overlap of two canonical gates.
   *
   * @param c three numbers
   * @param e three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Complex canonicalOverlap(double[] c, double[] e) {
    Native.length(c, 3, "c");
    Native.length(e, 3, "e");
    Object[] o = Native.call("canonical_overlap", false, c, e, Native.Out.f(2));
    return new Complex(((double[]) o[0])[0], ((double[]) o[0])[1]);
  }

  /**
   * Finds the overlap of two canonical gates.
   *
   * @param c three numbers
   * @param e three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static ComplexF canonicalOverlap(float[] c, float[] e) {
    Native.length(c, 3, "c");
    Native.length(e, 3, "e");
    Object[] o = Native.call("canonical_overlap", true, c, e, Native.Out.f(2));
    return new ComplexF(((float[]) o[0])[0], ((float[]) o[0])[1]);
  }

  /**
   * Finds the process fidelity of two canonical gates.
   *
   * @param c three numbers
   * @param e three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double canonicalProcessFidelity(double[] c, double[] e) {
    Native.length(c, 3, "c");
    Native.length(e, 3, "e");
    Object[] o = Native.call("canonical_process_fidelity", false, c, e, Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the process fidelity of two canonical gates.
   *
   * @param c three numbers
   * @param e three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float canonicalProcessFidelity(float[] c, float[] e) {
    Native.length(c, 3, "c");
    Native.length(e, 3, "e");
    Object[] o = Native.call("canonical_process_fidelity", true, c, e, Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the average gate infidelity of two canonical gates.
   *
   * @param c three numbers
   * @param e three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double canonicalAverageGateInfidelity(double[] c, double[] e) {
    Native.length(c, 3, "c");
    Native.length(e, 3, "e");
    Object[] o = Native.call("canonical_average_gate_infidelity", false, c, e, Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the average gate infidelity of two canonical gates.
   *
   * @param c three numbers
   * @param e three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float canonicalAverageGateInfidelity(float[] c, float[] e) {
    Native.length(c, 3, "c");
    Native.length(e, 3, "e");
    Object[] o = Native.call("canonical_average_gate_infidelity", true, c, e, Native.Out.f(1));
    return ((float[]) o[0])[0];
  }

  /**
   * Finds the three angles of the three-CNOT circuit of a gate.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] threeCnotAngles(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("three_cnot_angles", false, c, Native.Out.f(3));
    return (double[]) o[0];
  }

  /**
   * Finds the three angles of the three-CNOT circuit of a gate.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] threeCnotAngles(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("three_cnot_angles", true, c, Native.Out.f(3));
    return (float[]) o[0];
  }

  /**
   * Builds the gate of the three-CNOT circuit from its angles.
   *
   * @param angles three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 threeCnotCircuit(double[] angles) {
    Native.length(angles, 3, "angles");
    Object[] o = Native.call("three_cnot_circuit", false, angles, Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Builds the gate of the three-CNOT circuit from its angles.
   *
   * @param angles three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F threeCnotCircuit(float[] angles) {
    Native.length(angles, 3, "angles");
    Object[] o = Native.call("three_cnot_circuit", true, angles, Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Rebuilds a two-qubit gate from its KAK parts.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4 synthesize(Mat4 u) {
    Object[] o = Native.call("synthesize", false, u.data(), Native.Out.f(32));
    return new Mat4((double[]) o[0]);
  }

  /**
   * Rebuilds a two-qubit gate from its KAK parts.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static Mat4F synthesize(Mat4F u) {
    Object[] o = Native.call("synthesize", true, u.data(), Native.Out.f(32));
    return new Mat4F((float[]) o[0]);
  }

  /**
   * Finds the Weyl coordinates of a gate followed by SWAP.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] mirrorWeylCoordinates(Mat4 u) {
    Object[] o = Native.call("mirror_weyl_coordinates", false, u.data(), Native.Out.f(3));
    return (double[]) o[0];
  }

  /**
   * Finds the Weyl coordinates of a gate followed by SWAP.
   *
   * @param u a 4 by 4 matrix
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] mirrorWeylCoordinates(Mat4F u) {
    Object[] o = Native.call("mirror_weyl_coordinates", true, u.data(), Native.Out.f(3));
    return (float[]) o[0];
  }

  /**
   * Finds the mirror Weyl coordinates from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double[] mirrorFromWeyl(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("mirror_from_weyl", false, c, Native.Out.f(3));
    return (double[]) o[0];
  }

  /**
   * Finds the mirror Weyl coordinates from Weyl coordinates.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float[] mirrorFromWeyl(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("mirror_from_weyl", true, c, Native.Out.f(3));
    return (float[]) o[0];
  }

  /**
   * Finds the least number of CNOT gates from Weyl coordinates.
   *
   * @param c three numbers
   * @param tol the tolerance, at least 0
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static int cnotCountFromWeyl(double[] c, double tol) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("cnot_count_from_weyl", false, c, tol, Native.Out.i32());
    return ((int[]) o[0])[0];
  }

  /**
   * Finds the least number of CNOT gates from Weyl coordinates.
   *
   * @param c three numbers
   * @param tol the tolerance, at least 0
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static int cnotCountFromWeyl(float[] c, float tol) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("cnot_count_from_weyl", true, c, tol, Native.Out.i32());
    return ((int[]) o[0])[0];
  }

  /**
   * Finds the least number of CNOT gates for a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @param tol the tolerance, at least 0
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static int cnotCount(Mat4 u, double tol) {
    Object[] o = Native.call("cnot_count", false, u.data(), tol, Native.Out.i32());
    return ((int[]) o[0])[0];
  }

  /**
   * Finds the least number of CNOT gates for a two-qubit gate.
   *
   * @param u a 4 by 4 matrix
   * @param tol the tolerance, at least 0
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static int cnotCount(Mat4F u, float tol) {
    Object[] o = Native.call("cnot_count", true, u.data(), tol, Native.Out.i32());
    return ((int[]) o[0])[0];
  }

  /**
   * Tells whether Weyl coordinates belong to a perfect entangler.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static boolean isPerfectEntangler(double[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("is_perfect_entangler", false, c, Native.Out.i32());
    return ((int[]) o[0])[0] != 0;
  }

  /**
   * Tells whether Weyl coordinates belong to a perfect entangler.
   *
   * @param c three numbers
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static boolean isPerfectEntangler(float[] c) {
    Native.length(c, 3, "c");
    Object[] o = Native.call("is_perfect_entangler", true, c, Native.Out.i32());
    return ((int[]) o[0])[0] != 0;
  }

  /**
   * Finds the diamond distance from the phases of an eigenvalue list.
   *
   * @param phases the phases in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static double diamondDistanceFromPhases(double[] phases) {
    Objects.requireNonNull(phases, "phases");
    Object[] o = Native.call("diamond_distance_from_phases", false, phases, (long) phases.length, Native.Out.f(1));
    return ((double[]) o[0])[0];
  }

  /**
   * Finds the diamond distance from the phases of an eigenvalue list.
   *
   * @param phases the phases in radians
   * @return the result
   * @throws UnitaryException when the library rejects the input
   */
  public static float diamondDistanceFromPhases(float[] phases) {
    Objects.requireNonNull(phases, "phases");
    Object[] o = Native.call("diamond_distance_from_phases", true, phases, (long) phases.length, Native.Out.f(1));
    return ((float[]) o[0])[0];
  }
}
