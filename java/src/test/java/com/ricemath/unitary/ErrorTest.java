package com.ricemath.unitary;

/** A rejected input gives an exception with the error kind and its fields. */
public final class ErrorTest {
  private ErrorTest() {}

  public static void main(String[] args) throws Exception {
    try {
      Unitary.rx(Double.NaN);
      throw new AssertionError("no exception");
    } catch (UnitaryException e) {
      Support.check(e.kind() == UnitaryException.Kind.INVALID_INPUT, "kind");
      Support.check(e.field().equals("theta"), "field " + e.field());
      Support.check(e.argumentIndex() == 0, "argument");
      Support.check(!e.reason().isEmpty(), "reason");
    }
    try {
      Unitary.unitarityDefect(0, new double[0]);
      throw new AssertionError("no exception for d = 0");
    } catch (UnitaryException e) {
      Support.check(e.kind() == UnitaryException.Kind.INVALID_INPUT, "kind of d = 0");
    }
    try {
      Unitary.unitarityDefect(2, new double[] {1, 0});
      throw new AssertionError("no exception for a short matrix");
    } catch (UnitaryException e) {
      Support.check(e.expected().isPresent() || !e.reason().isEmpty(), "detail of a short matrix");
    }
    try {
      Unitary.weylCoordinates(new Unitary.Mat4(new double[3]));
      throw new AssertionError("short data accepted");
    } catch (IllegalArgumentException e) {
      Support.check(e.getMessage().contains("32"), "length message");
    }
    String message = NativeLoader.failureMessage();
    Support.check(message.contains("ricemath.unitary.lib") && message.contains(NativeLoader.fileName()), message);
    String missing = NativeLoader.missingPlatformMessage("freebsd", "riscv64");
    Support.check(missing.contains("freebsd-riscv64") && missing.contains("ricemath.unitary.lib"), missing);
    Support.check(NativeLoader.osName("Windows 11").equals("windows") && NativeLoader.archName("amd64").equals("x86_64"), "names");
    Support.check(NativeLoader.resourceFor("macos", "aarch64").equals("/native/macos-aarch64/libricemath_unitary_capi.dylib"), "path");
    Support.check(!Unitary.version().isEmpty(), "version");
    System.out.println("ErrorTest: ok");
  }
}
