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
      throw new UnsatisfiedLinkError(packedMissing.isEmpty() ? failureMessage() : packedMissing + "; " + failureMessage());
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

  /** Name of the operating system in the jar folder names: linux, macos or windows. */
  static String osName(String osProperty) {
    String os = osProperty.toLowerCase(java.util.Locale.ROOT);
    if (os.contains("win")) {
      return "windows";
    }
    if (os.contains("mac") || os.contains("darwin")) {
      return "macos";
    }
    return os.contains("linux") ? "linux" : os.replace(' ', '_');
  }

  /** Name of the processor architecture in the jar folder names: x86_64 or aarch64. */
  static String archName(String archProperty) {
    String arch = archProperty.toLowerCase(java.util.Locale.ROOT);
    if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
      return "x86_64";
    }
    if (arch.equals("aarch64") || arch.equals("arm64")) {
      return "aarch64";
    }
    return arch;
  }

  /** File name of the library on an operating system. */
  static String fileFor(String os) {
    switch (os) {
      case "windows":
        return BASE + ".dll";
      case "macos":
        return "lib" + BASE + ".dylib";
      default:
        return "lib" + BASE + ".so";
    }
  }

  /** Path of the library in the jar for a platform. */
  static String resourceFor(String os, String arch) {
    return "/native/" + os + "-" + arch + "/" + fileFor(os);
  }

  /** The error text for a platform that the jar does not hold. */
  static String missingPlatformMessage(String os, String arch) {
    return "the jar holds no C library for the platform " + os + "-" + arch + " (expected "
        + resourceFor(os, arch).substring(1) + "): set the system property " + PROPERTY
        + " to the path of the file " + fileFor(os) + ", or the environment variable " + ENVIRONMENT;
  }

  private static SymbolLookup tryPacked() {
    String os = osName(System.getProperty("os.name", ""));
    String arch = archName(System.getProperty("os.arch", ""));
    try (InputStream in = NativeLoader.class.getResourceAsStream(resourceFor(os, arch))) {
      if (in == null) {
        packedMissing = missingPlatformMessage(os, arch);
        return null;
      }
      Path dir = Files.createTempDirectory("ricemath-unitary");
      Path file = dir.resolve(fileFor(os));
      // Registered in this order, so the file goes first and then its folder, at the end of the process.
      dir.toFile().deleteOnExit();
      Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
      file.toFile().deleteOnExit();
      return tryPath(file);
    } catch (IOException e) {
      return null;
    }
  }

  private static String packedMissing = "";
}
