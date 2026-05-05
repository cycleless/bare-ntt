
<div align="center">
  <img src="static/bare-ntt.jpeg" alt="bare-ntt logo" width="150" />
  <h1>bare-ntt</h1>
  <p><b>Zero-allocation, div-free, bare-metal NTT over the Goldilocks field</b></p>
  <p><i>A Cycleless Open Source Release</i></p>
</div>

---

## The Philosophy (Why standard FFTs suck)
Most implementations of the Fast Fourier Transform (FFT) or Number Theoretic Transform (NTT) are bloated monsters. They rely on floating-point arithmetic (accumulating rounding errors), use slow standard libraries, and murder the CPU pipeline with bit-reversal permutations. 

**bare-ntt** is built differently. It's a mathematically exact, `no_std` brute-force engine designed for microcontrollers, FPGAs, and environments where every clock cycle counts. We mapped the algebraic limits of the prime field directly onto the physical limits of a 64-bit ALU. No floats. No `DIV` instructions. No dynamic allocations. Pure, deterministic silicon domination.

## Core Features
*   **Zero-Alloc & `#![no_std]`:** Operates entirely out-of-place via ping-pong buffers. Absolute memory determinism ($O(N)$).
*   **Compile-Time Twiddles (AOT):** Roots of unity are precomputed in `build.rs` and directly injected into the `.rodata` binary section via `global_asm!`. Zero runtime initialization cost.
*   **Div-Free Math:** Multiplication avoids the catastrophically slow modulo division hardware instruction, utilizing pure **branchless bit-shifts** and `overflowing_add`.
*   **Stockham Auto-Sort:** Completely eliminates the cache-destroying bit-reversal step found in Cooley-Tukey. Predictable, linear memory access patterns that keep the CPU pipeline fully saturated.
*   **Mathematically Exact:** Absolute precision. Zero FPU (Floating-Point Unit) required.

## The "Just Right" Use Cases (Slicing $O(N^2)$ to $O(N \log N)$)
FFT is the engine of the world, but float-based FFT is flawed. By dropping quadratic complexity inside a discrete Galois Field, we unlock bare-metal domination for:
*   **QNN Convolution Layers:** Run hyper-fast convolution layers for Quantized Neural Networks on pure integer math without a dedicated AI coprocessor.
*   **DNA Sequence Matching:** Exact, mathematical pattern matching on discrete genomics datasets at unprecedented speeds.
*   **Reality Simulation & Physics:** Deterministic physical engines and computations. Absolute bit-level reproducibility across different CPU architectures without float divergence.
*   **Realtime DSP for IoT:** Lidar, radar, and sensor processing on $2 microcontroller chips, immune to float-induced phantom artifacts.

## Architecture Deep Dive
How we cheat the system:
1.  **The Goldilocks Meme:** We operate in $\mathbb{F}_p$ where $p = 2^{64} - 2^{32} + 1$. It's called the "Goldilocks prime" because it fits *just right* into 64-bit registers. With 32 bits of 1s, 32 bits of 0s, and a trailing 1 (an "empty center" in binary), we obliterate the `DIV` instruction entirely, performing modular reduction using pure 32-bit boundary shifts and carry-adds.
2.  **Galois Field Integrity:** By staying inside an algebraic ring, there is no concept of "overflow" in the traditional sense. Exact convolution replaces lossy float arrays.
3.  **Assembly Injection:** We calculate $p-1/N$ exponentiations during compilation. Your bare-metal device just reads raw bytes from flash memory in 0 cycles.

## Frictionless Quickstart

```rust
#![no_std]
#![no_main]

use bare_ntt::stockham::butterfly_layer;

// Ping-pong buffers (out-of-place execution = no allocations)
static mut BUF_A: [u64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
static mut BUF_B: [u64; 8] = [0; 8];

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    unsafe {
        // Run the Stockham butterfly layer over the exact Galois Field
        // N = 8, step = 1, twiddle_stride = 1
        butterfly_layer(&BUF_A, &mut BUF_B, 8, 1, 1);
    }
    loop {} // Bare-metal halt
}
```

## License
**GNU AGPL v3.** 
*Deterministic math belongs to everyone.*

<div align="center">
  <img src="static/cycleless_100.png" alt="Cycleless Logo" width="60" />
  <p><b>CYCLELESS RnD</b><br><i>Zero Cycles. Absolute Precision.</i></p>
</div>


