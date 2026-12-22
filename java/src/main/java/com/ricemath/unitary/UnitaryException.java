package com.ricemath.unitary;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** Thrown when the C library rejects an input or fails. */
public final class UnitaryException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  /** The kind of error that the C library reports. */
  public enum Kind {
    /** An argument has a value that the function cannot use. */
    INVALID_INPUT,
    /** The function has no value for this input. */
    NO_VALUE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library caught a panic. */
    PANIC,
    /** An error of a kind that this version does not know. */
    UNKNOWN_ERROR
  }

  /** The error kind. */
  private final Kind kind;
  /** The zero-based argument position, or -1. */
  private final int argument;
  /** The field name. */
  private final String field;
  /** The reason text. */
  private final String reason;
  private final transient Long expected;
  private final transient Long found;
  private final transient Long index;
  private final transient Double expectedValue;
  private final transient Double foundValue;

  /**
   * Makes an exception from the fields of the C error detail.
   *
   * @param kind the error kind
   * @param argument the zero-based position of the argument, or -1
   * @param field the name of the field, or an empty text
   * @param reason the reason text of the library
   * @param expected the expected count, or null
   * @param found the found count, or null
   * @param index the index, or null
   * @param expectedValue the expected value, or null
   * @param foundValue the found value, or null
   */
  UnitaryException(Kind kind, int argument, String field, String reason, Long expected, Long found,
      Long index, Double expectedValue, Double foundValue) {
    super(kind + (field.isEmpty() ? "" : " (" + field + ")") + ": " + reason);
    this.kind = kind;
    this.argument = argument;
    this.field = field;
    this.reason = reason;
    this.expected = expected;
    this.found = found;
    this.index = index;
    this.expectedValue = expectedValue;
    this.foundValue = foundValue;
  }

  /**
   * Gives the error kind.
   *
   * @return the kind
   */
  public Kind kind() {
    return kind;
  }

  /**
   * Gives the position of the argument that caused the error.
   *
   * @return the zero-based position, or -1 when the library names none
   */
  public int argumentIndex() {
    return argument;
  }

  /**
   * Gives the name of the field that caused the error.
   *
   * @return the field name, empty when there is none
   */
  public String field() {
    return field;
  }

  /**
   * Gives the reason text of the library.
   *
   * @return the reason
   */
  public String reason() {
    return reason;
  }

  /**
   * Gives the expected count, when the library sets it.
   *
   * @return the expected count
   */
  public OptionalLong expected() {
    return expected == null ? OptionalLong.empty() : OptionalLong.of(expected);
  }

  /**
   * Gives the found count, when the library sets it.
   *
   * @return the found count
   */
  public OptionalLong found() {
    return found == null ? OptionalLong.empty() : OptionalLong.of(found);
  }

  /**
   * Gives the index of the bad entry, when the library sets it.
   *
   * @return the index
   */
  public OptionalLong index() {
    return index == null ? OptionalLong.empty() : OptionalLong.of(index);
  }

  /**
   * Gives the expected value, when the library sets it.
   *
   * @return the expected value
   */
  public OptionalDouble expectedValue() {
    return expectedValue == null ? OptionalDouble.empty() : OptionalDouble.of(expectedValue);
  }

  /**
   * Gives the found value, when the library sets it.
   *
   * @return the found value
   */
  public OptionalDouble foundValue() {
    return foundValue == null ? OptionalDouble.empty() : OptionalDouble.of(foundValue);
  }
}
