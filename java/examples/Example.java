import com.ricemath.unitary.Unitary;
import com.ricemath.unitary.UnitaryException;

/** The example of java/README.md. The gate compares its output with the page. */
public final class Example {
  private Example() {}

  public static void main(String[] args) {
    Unitary.Mat4 gate = Unitary.canonicalGate(Math.PI / 4, 0.0, 0.0);
    double[] weyl = Unitary.weylCoordinates(gate);
    System.out.printf("Weyl coordinates: %.6f %.6f %.6f%n", weyl[0], weyl[1] + 0.0, weyl[2] + 0.0);
    System.out.println("CNOT gates needed: " + Unitary.cnotCount(gate, 1e-9));
    double[] u = Unitary.rx(Math.PI / 2).data();
    System.out.printf("Defect of rx(pi/2): %.6f%n", Unitary.unitarityDefect(2, u));
    try {
      Unitary.rx(Double.NaN);
    } catch (UnitaryException e) {
      System.out.println("Error kind: " + e.kind());
      System.out.println("Field: " + e.field());
      System.out.println("Reason: " + e.reason());
    }
  }
}
