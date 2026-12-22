package com.ricemath.unitary;

import java.lang.reflect.Constructor;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Replays every row of the value tables of the repository, in both precisions. */
public final class ReplayTest {
  private ReplayTest() {}

  private static double[] numbers(String s) {
    if (s.equals("-")) {
      return new double[0];
    }
    return Arrays.stream(s.split(";")).mapToDouble(ReplayTest::parse).toArray();
  }

  private static double parse(String s) {
    return switch (s) {
      case "nan" -> Double.NaN;
      case "inf" -> Double.POSITIVE_INFINITY;
      case "-inf" -> Double.NEGATIVE_INFINITY;
      default -> Double.parseDouble(s);
    };
  }

  public static void main(String[] args) throws Exception {
    int rows = replay("tests/fixtures/values.tsv", false) + replay("tests/fixtures/values_f32.tsv", true);
    System.out.println("ReplayTest: " + rows + " rows agree");
  }

  private static Object build(Class<?> type, double[] a, int from, int n, boolean f32) throws Exception {
    double[] part = Arrays.copyOfRange(a, from, from + n);
    if (type == double[].class) {
      return part;
    }
    float[] fp = new float[n];
    for (int i = 0; i < n; i++) {
      fp[i] = (float) part[i];
    }
    if (type == float[].class) {
      return fp;
    }
    Constructor<?> c = type.getConstructors()[0];
    return c.newInstance(f32 ? (Object) fp : part);
  }

  private static int sliceLength(int i, int count, int total, int at, int d) {
    if (i == count - 1) {
      return total - at;
    }
    int full = 2 * d * d;
    return d >= 1 && d <= 16 && full <= total ? full : (total / 2) / 2 * 2;
  }

  static Object[] arguments(Method m, double[] a, double[] ints, boolean f32) throws Exception {
    Class<?>[] types = m.getParameterTypes();
    Object[] out = new Object[types.length];
    int at = 0;
    boolean slice = types[0] == int.class;
    for (int i = 0; i < types.length; i++) {
      Class<?> t = types[i];
      if (t == int.class) {
        out[i] = (int) ints[0];
      } else if (t == double.class) {
        out[i] = a[at++];
      } else if (t == float.class) {
        out[i] = (float) a[at++];
      } else {
        int n = t.getSimpleName().startsWith("Mat2") ? 8 : t.getSimpleName().startsWith("Mat4") ? 32
            : slice ? sliceLength(i, types.length, a.length, at, (int) ints[0]) : a.length - at;
        out[i] = build(t, a, at, n, f32);
        at += n;
      }
    }
    Support.check(at == a.length, "argument count of " + m.getName() + " " + at + " vs " + a.length + " ints " + Arrays.toString(ints));
    return out;
  }

  private static double[] observe(String name, double[] raw) {
    switch (name) {
      case "symmetric_unitary_eigen":
        return Arrays.copyOfRange(raw, 0, 4);
      case "weyl_chamber":
        return Arrays.copyOfRange(raw, 7, 10);
      case "kak_decompose":
        return Arrays.copyOfRange(raw, 17, 20);
      case "kron_factor":
        double[] r = new double[4];
        int[] j = {1, 3, 9, 11};
        for (int i = 0; i < 4; i++) {
          r[i] = Math.hypot(raw[j[i]], raw[j[i] + 1]);
        }
        return r;
      default:
        return raw;
    }
  }

  private static int replay(String file, boolean f32) throws Exception {
    List<String> lines = Files.readAllLines(Path.of(file));
    double eps = f32 ? Math.ulp(1.0f) : Math.ulp(1.0);
    Set<String> seen = new HashSet<>();
    int rows = 0;
    for (String line : lines) {
      if (line.startsWith("#") || line.startsWith("function\t")) {
        continue;
      }
      String[] c = line.split("\t");
      Method m = Support.find(Support.camel(c[0]), f32);
      Support.check(m != null, "no Java method for " + c[0]);
      seen.add(c[0]);
      double[] ints = numbers(c[3]);
      Object[] call = arguments(m, numbers(c[4]), ints, f32);
      String label = file + " " + c[0] + " " + c[2];
      if (!c[5].equals("-")) {
        try {
          Support.invoke(m, call);
          throw new AssertionError(label + ": no exception");
        } catch (UnitaryException e) {
          String[] want = c[5].split(":");
          String kind = want[0].equals("NoValue") ? "NO_VALUE" : "INVALID_INPUT";
          Support.check(e.kind().name().equals(kind), label + ": kind " + e.kind() + " not " + kind);
          if (want.length > 1) {
            Support.check(e.field().equals(want[1]), label + ": field " + e.field() + " not " + want[1]);
          }
        }
      } else {
        double[] got = observe(c[0], Support.flat(Support.invoke(m, call)));
        double[] want = numbers(c[6]);
        double bound = Double.parseDouble(c[8]) * eps * Double.parseDouble(c[7]);
        Support.check(got.length == want.length, label + ": shape " + got.length + " vs " + want.length);
        for (int i = 0; i < want.length; i++) {
          Support.check(Math.abs(got[i] - want[i]) <= bound, label + ": value " + i + " " + got[i] + " vs " + want[i]);
        }
      }
      rows++;
    }
    Support.check(seen.size() == 26, file + ": " + seen.size() + " functions replayed, wanted 26");
    return rows;
  }
}
