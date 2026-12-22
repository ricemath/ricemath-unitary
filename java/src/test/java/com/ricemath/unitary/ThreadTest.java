package com.ricemath.unitary;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

/** Four threads call the library at the same time and get the answers of a single thread. */
public final class ThreadTest {
  private ThreadTest() {}

  public static void main(String[] args) throws Exception {
    double[] u = {0.6, 0, 0.8, 0, -0.8, 0, 0.6, 0};
    double want = Unitary.unitarityDefect(2, u);
    double[] gate = Unitary.rx(0.75).data();
    AtomicReference<Throwable> failure = new AtomicReference<>();
    List<Thread> threads = new ArrayList<>();
    for (int t = 0; t < 4; t++) {
      Thread th = new Thread(() -> {
        try {
          for (int i = 0; i < 3000; i++) {
            Support.check(Arrays.equals(gate, Unitary.rx(0.75).data()), "rx differs");
            Support.check(Unitary.unitarityDefect(2, u) == want, "defect differs");
            Support.check(Unitary.kakDecompose(Unitary.canonicalGate(0.3, 0.2, 0.1)).c().length == 3, "kak");
          }
        } catch (Throwable e) {
          failure.compareAndSet(null, e);
        }
      });
      threads.add(th);
      th.start();
    }
    for (Thread th : threads) {
      th.join();
    }
    if (failure.get() != null) {
      throw new AssertionError("a thread failed", failure.get());
    }
    System.out.println("ThreadTest: 4 threads agree");
  }
}
