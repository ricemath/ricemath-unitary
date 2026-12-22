package com.ricemath.unitary;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/** Finds the C library: property, environment variable, packed in the jar, system path. */
final class NativeLoader {
  static final String PROPERTY = "ricemath.unitary.lib";
  static final String ENVIRONMENT = "RICEMATH_UNITARY_LIB";
  private static final String BASE = "ricemath_unitary_capi";

  private NativeLoader() {}

  static String fileName() {
    return System.mapLibraryName(BASE);
  }

  static String failureMessage() {
    return "cannot load the C library " + fileName() + ": set the system property " + PROPERTY
        + " to the path of the file " + fileName() + " (or the environment variable " + ENVIRONMENT
        + "), pack it in the jar, or put it on the system library path";
  }

  static SymbolLookup load() {
    String named = System.getProperty(PROPERTY);
    if (named != null && !named.isEmpty()) {
      SymbolLookup found = tryPath(Path.of(named));
      if (found != null) {
        return found;
      }
    }
    String env = System.getenv(ENVIRONMENT);
    if (env != null && !env.isEmpty()) {
      SymbolLookup found = tryPath(Path.of(env));
      if (found != null) {
        return found;
      }
    }
    SymbolLookup packed = tryPacked();
    if (packed != null) {
      return packed;
    }
    try {
      return SymbolLookup.libraryLookup(fileName(), Arena.global());
    } catch (IllegalArgumentException e) {
      throw new UnsatisfiedLinkError(failureMessage());
    }
  }

  private static SymbolLookup tryPath(Path path) {
    if (!Files.isRegularFile(path)) {
      return null;
    }
    try {
      return SymbolLookup.libraryLookup(path, Arena.global());
    } catch (IllegalArgumentException e) {
      return null;
    }
  }

  private static SymbolLookup tryPacked() {
    try (InputStream in = NativeLoader.class.getResourceAsStream("/com/ricemath/unitary/native/" + fileName())) {
      if (in == null) {
        return null;
      }
      Path dir = Files.createTempDirectory("ricemath-unitary");
      Path file = dir.resolve(fileName());
      Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
      file.toFile().deleteOnExit();
      dir.toFile().deleteOnExit();
      return tryPath(file);
    } catch (IOException e) {
      return null;
    }
  }
}
