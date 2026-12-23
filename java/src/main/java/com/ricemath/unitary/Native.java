package com.ricemath.unitary;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;

/** The calls into the C library. Each call has its own confined arena. */
final class Native {
  private static final int DETAIL_SIZE = 208;
  private static final Linker LINKER = Linker.nativeLinker();
  private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
  private static final SymbolLookup LOOKUP = NativeLoader.load();

  /** An output buffer: kind f (floats of the precision), i (int32) or r (raw bytes). */
  record Out(char kind, int n) {
    static Out f(int n) {
      return new Out('f', n);
    }

    static Out i32() {
      return new Out('i', 1);
    }

    static Out raw(int bytes) {
      return new Out('r', bytes);
    }
  }

  private Native() {}

  static void length(Object array, int n, String name) {
    Objects.requireNonNull(array, name);
    int len = array instanceof double[] d ? d.length : ((float[]) array).length;
    if (len != n) {
      throw new IllegalArgumentException(name + " needs " + n + " numbers, got " + len);
    }
  }

  static void complexLength(Object array, String name) {
    Objects.requireNonNull(array, name);
    int len = array instanceof double[] d ? d.length : ((float[]) array).length;
    if (len % 2 != 0) {
      throw new UnitaryException(UnitaryException.Kind.INVALID_INPUT, -1, name,
          "needs re, im pairs, got " + len + " numbers", null, (long) len, null, null, null);
    }
  }

  private static MethodHandle handle(String symbol, FunctionDescriptor fd) {
    return HANDLES.computeIfAbsent(symbol, s -> LINKER.downcallHandle(
        LOOKUP.find(s).orElseThrow(() -> new UnsatisfiedLinkError("symbol " + s + " is missing in " + NativeLoader.fileName())), fd));
  }

  static String version() {
    try {
      MethodHandle mh = handle("rm_unitary_version", FunctionDescriptor.of(ValueLayout.ADDRESS));
      MemorySegment p = (MemorySegment) mh.invoke();
      return p.reinterpret(256).getString(0);
    } catch (Throwable t) {
      throw wrap(t);
    }
  }

  private static RuntimeException wrap(Throwable t) {
    if (t instanceof RuntimeException r) {
      return r;
    }
    return new IllegalStateException(t);
  }

  static Object[] call(String fn, boolean f32, Object... args) {
    String symbol = "rm_unitary_" + fn + (f32 ? "_f32" : "");
    try (Arena arena = Arena.ofConfined()) {
      int n = args.length + 1;
      MemoryLayout[] layouts = new MemoryLayout[n];
      Object[] actual = new Object[n];
      MemorySegment[] outs = new MemorySegment[args.length];
      for (int i = 0; i < args.length; i++) {
        Object a = args[i];
        if (a instanceof Double v) {
          layouts[i] = ValueLayout.JAVA_DOUBLE;
          actual[i] = v;
        } else if (a instanceof Float v) {
          layouts[i] = ValueLayout.JAVA_FLOAT;
          actual[i] = v;
        } else if (a instanceof Long v) {
          layouts[i] = ValueLayout.JAVA_LONG;
          actual[i] = v;
        } else if (a instanceof double[] v) {
          layouts[i] = ValueLayout.ADDRESS;
          actual[i] = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, v);
        } else if (a instanceof float[] v) {
          layouts[i] = ValueLayout.ADDRESS;
          actual[i] = arena.allocateFrom(ValueLayout.JAVA_FLOAT, v);
        } else if (a instanceof Out o) {
          layouts[i] = ValueLayout.ADDRESS;
          long bytes = switch (o.kind()) {
            case 'f' -> (long) o.n() * (f32 ? 4 : 8);
            case 'i' -> 4;
            default -> o.n();
          };
          outs[i] = arena.allocate(bytes, 8);
          actual[i] = outs[i];
        } else {
          throw new IllegalArgumentException("bad argument type");
        }
      }
      MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
      layouts[n - 1] = ValueLayout.ADDRESS;
      actual[n - 1] = detail;
      MethodHandle mh = handle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
      int status = (int) mh.invokeWithArguments(actual);
      if (status != 0) {
        throw error(status, detail);
      }
      Object[] result = new Object[args.length];
      int k = 0;
      for (int i = 0; i < args.length; i++) {
        if (args[i] instanceof Out o) {
          result[k++] = switch (o.kind()) {
            case 'f' -> f32 ? (Object) outs[i].toArray(ValueLayout.JAVA_FLOAT) : outs[i].toArray(ValueLayout.JAVA_DOUBLE);
            case 'i' -> outs[i].toArray(ValueLayout.JAVA_INT);
            default -> outs[i].toArray(ValueLayout.JAVA_BYTE);
          };
        }
      }
      return result;
    } catch (RuntimeException e) {
      throw e;
    } catch (Throwable t) {
      throw wrap(t);
    }
  }

  private static UnitaryException error(int status, MemorySegment d) throws Throwable {
    MethodHandle kindOf = handle("rm_unitary_error_kind", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
    int code = (int) kindOf.invokeExact(status);
    UnitaryException.Kind kind = switch (code) {
      case 1 -> UnitaryException.Kind.INVALID_INPUT;
      case 2 -> UnitaryException.Kind.NO_VALUE;
      case 3 -> UnitaryException.Kind.NULL_POINTER;
      case 4 -> UnitaryException.Kind.PANIC;
      default -> UnitaryException.Kind.UNKNOWN_ERROR;
    };
    int set = d.get(ValueLayout.JAVA_INT, 4);
    int position = status >= 256 ? (status >>> 8) - 1 : -1;
    return new UnitaryException(kind, position, text(d, 48, 32), text(d, 80, 128),
        (set & 1) != 0 ? d.get(ValueLayout.JAVA_LONG, 8) : null,
        (set & 2) != 0 ? d.get(ValueLayout.JAVA_LONG, 16) : null,
        (set & 4) != 0 ? d.get(ValueLayout.JAVA_LONG, 24) : null,
        (set & 8) != 0 ? d.get(ValueLayout.JAVA_DOUBLE, 32) : null,
        (set & 16) != 0 ? d.get(ValueLayout.JAVA_DOUBLE, 40) : null);
  }

  private static String text(MemorySegment d, long at, int max) {
    byte[] bytes = new byte[max];
    int n = 0;
    while (n < max && d.get(ValueLayout.JAVA_BYTE, at + n) != 0) {
      bytes[n] = d.get(ValueLayout.JAVA_BYTE, at + n);
      n++;
    }
    return new String(bytes, 0, n, StandardCharsets.UTF_8);
  }
}
