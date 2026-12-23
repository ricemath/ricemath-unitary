package com.ricemath.unitary;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.util.ArrayList;
import java.util.List;

/** Helpers that the plain test programs share. */
final class Support {
  private Support() {}

  static void check(boolean ok, String message) {
    if (!ok) {
      throw new AssertionError(message);
    }
  }

  static boolean isFloatType(Class<?> c) {
    return c == float.class || c == float[].class || c.getSimpleName().endsWith("F");
  }

  /** Finds the public method of Unitary with this name and precision. */
  static Method find(String name, boolean f32) {
    for (Method m : Unitary.class.getMethods()) {
      if (!m.getName().equals(name)) {
        continue;
      }
      boolean anyFloat = false;
      for (Class<?> p : m.getParameterTypes()) {
        anyFloat |= isFloatType(p);
      }
      if (anyFloat == f32) {
        return m;
      }
    }
    return null;
  }

  static String camel(String name) {
    String[] p = name.split("_");
    StringBuilder b = new StringBuilder(p[0]);
    for (int i = 1; i < p.length; i++) {
      b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
    }
    return b.toString();
  }

  static Object invoke(Method m, Object... args) throws Exception {
    try {
      return m.invoke(null, args);
    } catch (InvocationTargetException e) {
      if (e.getCause() instanceof Exception ex) {
        throw ex;
      }
      throw e;
    }
  }

  /** Flattens a result to numbers, in the order of the record components. */
  static void flatten(Object v, List<Double> out) throws Exception {
    if (v instanceof Number n) {
      out.add(n.doubleValue());
    } else if (v instanceof double[] a) {
      for (double x : a) {
        out.add(x);
      }
    } else if (v instanceof float[] a) {
      for (float x : a) {
        out.add((double) x);
      }
    } else if (v != null && v.getClass().isRecord()) {
      for (RecordComponent c : v.getClass().getRecordComponents()) {
        if (!List.class.isAssignableFrom(c.getType())) {
          flatten(c.getAccessor().invoke(v), out);
        }
      }
    }
  }

  static double[] flat(Object v) throws Exception {
    List<Double> out = new ArrayList<>();
    flatten(v, out);
    return out.stream().mapToDouble(Double::doubleValue).toArray();
  }
}
