# Silo single-threaded performance test

Single-threaded performance is still important because of:
- algorithms that cannot be parallelized.
- legacy single-threaded software.

### Description of the performance test

The serial implementation uses a single thread (and thus a single CPU core). The same work is performed but in a serial manner. No synchronization is needed.

Unlike the other (multi-threaded) implementations, this one uses just a small amount of memory and is thus very unlikely to take advantage of the greater amount of cache memory in the newer CPUs.

| CPU / Language | C++ | | Rust | Rust/C++ | | Java | Java/C++ |
|---|---|---|---|---|---|---|---|
| **Allwinner A64** | 79 | | 59 | 74% | | 46 | 58% |
| **Broadcom BCM2711** | 231 | | 170 | 73% | | 137 | 59% |
| **Intel Core i5-4210M** | 413 | | 317 | 76% | | 261 | 63% |
| **Intel Core i5-10210U** | 362 | | 284 | 78% | | 227 | 62% |
| **AMD Ryzen 6800U** | 522 | | 390 | 74% | | 336 | 64% |
| **AMD Ryzen 7735HS** | 622 | | 466 | 74% | | 400 | 64% |

- Single-core CPU improvements in x86-64 are still happenning but very slowly.
- The CPU frequency still matters.
- Out-of-order speculative execution (Broadcom BCM2711, Cortex A72) is a great improvement over in-order (Allwinner A64, Cortex A53) execution. The difference between the results from these two CPUs is much higher than the difference between their frequencies (the latter is about 1.6x).
