import com.ricemath.unitary.kotlin.ErrorKind
import com.ricemath.unitary.kotlin.Mat4
import com.ricemath.unitary.kotlin.UnitaryException
import com.ricemath.unitary.kotlin.rx
import com.ricemath.unitary.kotlin.unitarityDefect
import com.ricemath.unitary.kotlin.version
import com.ricemath.unitary.kotlin.weylCoordinates
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.ulp
import kotlin.system.exitProcess

private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/unitary/kotlin/Unitary.kt"
private const val HEADER = "capi/include/ricemath_unitary.h"
private const val PAGE = "kotlin/README.md"
private const val REASONS = "kotlin/not-in-this-package.tsv"

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(name: String): String {
    val p = name.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun functionsClass(): Class<*> = Class.forName("com.ricemath.unitary.kotlin.UnitaryFunctions")

private fun isFloatType(c: Class<*>): Boolean =
    c == Float::class.javaPrimitiveType || c == FloatArray::class.java || c.simpleName.endsWith("F")

/** Finds the public wrapper function with this name and precision. */
private fun find(name: String, f32: Boolean): Method? =
    functionsClass().methods.firstOrNull { m ->
        !m.isSynthetic && m.name == name && m.parameterTypes.any { isFloatType(it) } == f32
    }

private fun invoke(m: Method, args: Array<Any?>): Any? =
    try {
        m.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }

private fun flatten(v: Any?, out: MutableList<Double>) {
    when {
        v is Number -> out.add(v.toDouble())
        v is DoubleArray -> v.forEach { out.add(it) }
        v is FloatArray -> v.forEach { out.add(it.toDouble()) }
        v != null && v.javaClass.isRecord ->
            for (c in v.javaClass.recordComponents) {
                if (!List::class.java.isAssignableFrom(c.type)) flatten(c.accessor.invoke(v), out)
            }
    }
}

private fun flat(v: Any?): DoubleArray {
    val out = ArrayList<Double>()
    flatten(v, out)
    return out.toDoubleArray()
}

/** Tests that each C function has a Kotlin call or a reason. */
private fun coverage() {
    val header = Files.readString(Path.of(HEADER))
    val wrapper = Files.readString(Path.of(WRAPPER))
    val reasons = Files.readAllLines(Path.of(REASONS)).filter { it.isNotBlank() }
        .associate { line ->
            val parts = line.split("\t")
            check(parts.size == 2 && parts[1].isNotBlank(), "no reason in $REASONS: $line")
            parts[0] to parts[1]
        }
    val names = Regex("(?m)^[A-Za-z_][\\w *]*?\\brm_unitary_(\\w+)\\(").findAll(header)
        .map { it.groupValues[1] }.toSortedSet()
    check(names.isNotEmpty(), "the header parse found no function in $HEADER")
    val bases = names.map { if (it.endsWith("_f32")) it.dropLast(4) else it }.toSortedSet()
    val missing = bases.filter { !wrapper.contains("= J.${camel(it)}(") && it !in reasons }
    check(missing.isEmpty(), "no Kotlin call and no line in $REASONS: $missing")
    val stale = reasons.keys.filter { wrapper.contains("= J.${camel(it)}(") }
    check(stale.isEmpty(), "a line of $REASONS names a function that has a call: $stale")
    println("coverage: ${names.size} C functions covered (${reasons.size} with a reason)")
}

private fun numbers(s: String): DoubleArray =
    if (s == "-") {
        DoubleArray(0)
    } else {
        s.split(";").map {
            when (it) {
                "nan" -> Double.NaN
                "inf" -> Double.POSITIVE_INFINITY
                "-inf" -> Double.NEGATIVE_INFINITY
                else -> it.toDouble()
            }
        }.toDoubleArray()
    }

private fun build(type: Class<*>, a: DoubleArray, from: Int, n: Int, f32: Boolean): Any {
    val part = a.copyOfRange(from, from + n)
    if (type == DoubleArray::class.java) return part
    val fp = FloatArray(n) { part[it].toFloat() }
    if (type == FloatArray::class.java) return fp
    return type.constructors[0].newInstance(if (f32) fp else part)
}

private fun sliceLength(i: Int, count: Int, total: Int, at: Int, d: Int): Int {
    if (i == count - 1) return total - at
    val full = 2 * d * d
    return if (d in 1..16 && full <= total) full else (total / 2) / 2 * 2
}

private fun arguments(m: Method, a: DoubleArray, ints: DoubleArray, f32: Boolean): Array<Any?> {
    val types = m.parameterTypes
    val out = arrayOfNulls<Any?>(types.size)
    var at = 0
    val slice = types[0] == Int::class.javaPrimitiveType
    for (i in types.indices) {
        val t = types[i]
        if (t == Int::class.javaPrimitiveType) {
            out[i] = ints[0].toInt()
        } else if (t == Double::class.javaPrimitiveType) {
            out[i] = a[at++]
        } else if (t == Float::class.javaPrimitiveType) {
            out[i] = a[at++].toFloat()
        } else {
            val n = if (t.simpleName.startsWith("Mat2")) 8
            else if (t.simpleName.startsWith("Mat4")) 32
            else if (slice) sliceLength(i, types.size, a.size, at, ints[0].toInt())
            else a.size - at
            out[i] = build(t, a, at, n, f32)
            at += n
        }
    }
    check(at == a.size, "argument count of ${m.name}: $at of ${a.size}")
    return out
}

private fun observe(name: String, raw: DoubleArray): DoubleArray =
    when (name) {
        "symmetric_unitary_eigen" -> raw.copyOfRange(0, 4)
        "weyl_chamber" -> raw.copyOfRange(7, 10)
        "kak_decompose" -> raw.copyOfRange(17, 20)
        "kron_factor" -> intArrayOf(1, 3, 9, 11).map { hypot(raw[it], raw[it + 1]) }.toDoubleArray()
        else -> raw
    }

private fun replayFile(file: String, f32: Boolean, seen: MutableSet<String>): Int {
    val eps = if (f32) 1.0f.ulp.toDouble() else 1.0.ulp
    var rows = 0
    for (line in Files.readAllLines(Path.of(file))) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val c = line.split("\t")
        val m = find(camel(c[0]), f32)
        check(m != null, "no Kotlin function for ${c[0]}")
        seen.add(c[0])
        val call = arguments(m!!, numbers(c[4]), numbers(c[3]), f32)
        val label = "$file ${c[0]} ${c[2]}"
        if (c[5] != "-") {
            val error = try {
                invoke(m, call)
                null
            } catch (e: UnitaryException) {
                e
            }
            check(error != null, "$label: no exception")
            val want = c[5].split(":")
            val kind = if (want[0] == "NoValue") ErrorKind.NO_VALUE else ErrorKind.INVALID_INPUT
            check(error!!.kind() == kind, "$label: kind ${error.kind()} not $kind")
            if (want.size > 1) check(error.field() == want[1], "$label: field ${error.field()}")
        } else {
            val got = observe(c[0], flat(invoke(m, call)))
            val want = numbers(c[6])
            val bound = c[8].toDouble() * eps * c[7].toDouble()
            check(got.size == want.size, "$label: shape ${got.size} vs ${want.size}")
            for (i in want.indices) {
                check(abs(got[i] - want[i]) <= bound, "$label: value $i ${got[i]} vs ${want[i]}")
            }
        }
        rows++
    }
    return rows
}

/** Replays the value tables that the Java tests replay, with the same tolerances. */
private fun replay() {
    val seen = HashSet<String>()
    val rows = replayFile("tests/fixtures/values.tsv", false, seen) +
        replayFile("tests/fixtures/values_f32.tsv", true, seen)
    check(rows > 0, "no row was replayed")
    val wrapper = Files.readString(Path.of(WRAPPER))
    val callable = Regex("(?m)^fun (\\w+)\\(").findAll(wrapper).map { it.groupValues[1] }.toSortedSet()
    val replayed = seen.map { camel(it) }.toSet()
    for (name in callable.filter { it !in replayed }) {
        println("replay: $name has no replay data (the value tables have no row for it); not a failure")
    }
    println("replay: $rows rows agree")
}

private inline fun expectError(what: String, body: () -> Unit): UnitaryException {
    try {
        body()
    } catch (e: UnitaryException) {
        return e
    }
    throw AssertionError("no exception for $what")
}

/** Tests the error type and the check of the data length. */
private fun errors() {
    val e = expectError("NaN") { rx(Double.NaN) }
    check(e.kind() == ErrorKind.INVALID_INPUT, "kind")
    check(e.field() == "theta", "field ${e.field()}")
    check(e.argumentIndex() == 0, "argument")
    check(e.reason().isNotEmpty(), "reason")
    expectError("d = 0") { unitarityDefect(0, DoubleArray(0)) }
    val short = expectError("short matrix") { unitarityDefect(2, doubleArrayOf(1.0, 0.0)) }
    check(short.expected().isPresent || short.reason().isNotEmpty(), "detail of a short matrix")
    try {
        weylCoordinates(Mat4(DoubleArray(3)))
        throw AssertionError("short data accepted")
    } catch (x: IllegalArgumentException) {
        check(x.message!!.contains("32"), "length message")
    }
    check(version().isNotEmpty(), "version")
    println("errors: ok")
}

/** Tests that the page lists each function, and that its example is the example file. */
private fun page() {
    val page = Files.readString(Path.of(PAGE))
    val wrapper = Files.readString(Path.of(WRAPPER))
    check(!page.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    val names = Regex("(?m)^fun (\\w+)\\(").findAll(wrapper).map { it.groupValues[1] }.toSortedSet()
    check(names.isNotEmpty(), "no function in the wrapper")
    val missing = names.filter { !page.contains("| `$it` |") }
    check(missing.isEmpty(), "no line in the function table of the page: $missing")
    val example = Files.readString(Path.of("kotlin/examples/Example.kt"))
    check(page.contains("```kotlin\n$example```"), "the example on the page differs from kotlin/examples/Example.kt")
    println("page: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    val tests = mapOf("coverage" to ::coverage, "replay" to ::replay, "errors" to ::errors, "page" to ::page)
    val test = tests[args.firstOrNull()]
    if (test == null) {
        System.err.println("usage: TestMain coverage|replay|errors|page")
        exitProcess(2)
    }
    test()
}
