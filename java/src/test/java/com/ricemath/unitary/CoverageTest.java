package com.ricemath.unitary;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method, or a named reason in java/README.md. */
public final class CoverageTest {
  private CoverageTest() {}

  public static void main(String[] args) throws Exception {
    String header = Files.readString(Path.of("capi/include/ricemath_unitary.h"));
    String readme = Files.readString(Path.of("java/README.md"));
    Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*) \\*?rm_unitary_(\\w+)\\(").matcher(header);
    List<String> problems = new ArrayList<>();
    int count = 0;
    while (m.find()) {
      count++;
      String c = m.group(1);
      boolean f32 = c.endsWith("_f32");
      String base = f32 ? c.substring(0, c.length() - 4) : c;
      if (Support.find(Support.camel(base), f32) != null) {
        continue;
      }
      if (!readme.contains("`rm_unitary_" + c + "`")) {
        problems.add(c);
      }
    }
    Support.check(count >= 100, "header parse found only " + count + " functions");
    Support.check(problems.isEmpty(), "no Java method and no reason in java/README.md: " + problems);
    System.out.println("CoverageTest: " + count + " functions covered");
  }
}
