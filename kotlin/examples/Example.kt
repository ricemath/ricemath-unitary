import com.ricemath.unitary.kotlin.UnitaryException
import com.ricemath.unitary.kotlin.canonicalGate
import com.ricemath.unitary.kotlin.cnotCount
import com.ricemath.unitary.kotlin.rx
import com.ricemath.unitary.kotlin.unitarityDefect
import com.ricemath.unitary.kotlin.weylCoordinates

/** The example of kotlin/README.md. The gate compares its output with the page. */
fun main() {
    val gate = canonicalGate(a = Math.PI / 4, b = 0.0, c = 0.0)
    val weyl = weylCoordinates(gate)
    println("Weyl coordinates: " + weyl.joinToString(" ") { "%.6f".format(it + 0.0) })
    println("CNOT gates needed: " + cnotCount(gate))
    val u = rx(Math.PI / 2).data()
    println("Defect of rx(pi/2): " + "%.6f".format(unitarityDefect(d = 2, u = u)))
    try {
        rx(Double.NaN)
    } catch (e: UnitaryException) {
        println("Error kind: " + e.kind())
        println("Field: " + e.field())
        println("Reason: " + e.reason())
    }
}
