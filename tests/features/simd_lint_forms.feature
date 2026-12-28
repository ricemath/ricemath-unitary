Feature: Target condition on mod simd
  Scenario: Only the three target conditions on mod simd are accepted
    Given the mod simd attribute in src/lib.rs agrees with the kernel files that exist
    When tools/lint/check_lints.py and its self-test run
    Then the rule accepts any(x86_64, aarch64), aarch64 alone and x86_64 alone
    And a form with another target and a form with no target condition fail
