# Silo Java performance test

## Build

You need Apache Maven and a Java Development Kit (version 8 or newer). The Debian package names are ***maven*** and ***default-jdk***, respectively.

`$ cd silo/java`  
`$ mvn clean package`  

The resulting JAR is `target/silo-*.jar`.

## Running the reference test

`silo.jar` must be run from the top directory of the silo project. There is only one command-line parameter, specifying the implementation type:

| Implementation | Queue type | Non-blocking |
|---|---|---|
| `concurrent` | [ConcurrentLinkedQueue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/ConcurrentLinkedQueue.html)<br/>*the same algorithm as `michael_scott` in C++* | mostly (wrapped by `blown_queue`) |
| `transfer` | [LinkedTransferQueue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/LinkedTransferQueue.html) | mostly (wrapped by `blown_queue`) |
| `jctools` | [JCTools MpmcArrayQueue](https://javadoc.io/doc/org.jctools/jctools-core/latest/org/jctools/queues/MpmcArrayQueue.html)<br/>*the same algorithm as `vyukov` in C++* | mostly (wrapped by `blown_queue`) |
| `textbook` | a simple blocking bounded queue using only Java SE (ArrayDeque, ReentrantLock and Condition) | no |
| `blocking_array` | [ArrayBlockingQueue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/ArrayBlockingQueue.html) | no |
| `blocking_linked` | [LinkedBlockingQueue](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/concurrent/LinkedBlockingQueue.html) | no |
| `syncless` | queueless, with no synchronization overhead | yes |
| `serial` | single-threaded | N/A |

## Test results

### Test results per implementation

| Implementation / CPU (hardware parallelism) | Allwinner A64 (4) | Broadcom BCM2711 (4) | Intel Core i5-4210M (4) | Intel Core i5-10210U (8) | AMD Ryzen 6800U (16) | AMD Ryzen 7735HS (16) |
|---|---|---|---|---|---|---|
| `concurrent` (% of `syncless`) | 160 (89%) | 453 (85%) | 525 (98%) | 820 (89%) | 2062 (97%) | 2175 (87%) |
| `transfer` (% of `syncless`) | 158 (88%) | 449 (85%) | 527 (98%) | 820 (89%) | 1977 (93%) | 2260 (91%) |
| `jctools` (% of `syncless`) | 165 (92%) | 462 (87%) | 512 (95%) | 860 (93%) | 2155 (101%) | 2383 (96%) |
| `textbook` (% of `syncless`) | 147 (82%) | 321 (60%) | 352 (65%) | 474 (51%) | 923 (43%) | 1094 (44%) |
| `blocking_array` (% of `syncless`) | 163 (91%) | 353 (66%) | 390 (72%) | 555 (60%) | 1204 (56%) | 1441 (58%) |
| `blocking_linked` (% of `syncless`) | 109 (60%) | 311 (58%) | 361 (67%) | 503 (54%) | 761 (35%) | 839 (33%) |
| `syncless` (% of `syncless`) | 179 (100%) | 528 (100%) | 535 (100%) | 917 (100%) | 2118 (100%) | 2472 (100%) |
| `serial` (% of `syncless`) | 46 (25%) | 137 (25%) | 258 (48%) | 226 (24%) | 336 (15%) | 400 (16%) |

- `jctools` is the winner among the queues.
- `blocking_array` and `textbook` are very similar in their implementations and virtually identical when it comes to synchronization, yet the former is noticeably better than the latter at higher parallelism levels. The cause is unknown.
- The Java test measurements are much less stable than the ones of C++ and Rust. There are two likely causes: the garbage collector and the JIT compiler. Both are known to affect performance in a non-deterministic manner. 
- In addition to or as a consequence of the above, the thread scheduler is very unfair (in a random manner). In the `syncless` implementation, the most privileged thread finishes its job at less than 90% of the total job done. Thus this implementation is very far from perfect and its measurements are especially unstable. 

### Test results per JVM version

| Implementation - JVM / CPU (hardware parallelism) | Allwinner A64 (4) | Broadcom BCM2711 (4) | Intel Core i5-4210M (4) | Intel Core i5-10210U (8) | AMD Ryzen 6800U (16) | AMD Ryzen 7735HS (16) |
|---|---|---|---|---|---|---|
| concurrent - 8 (% of JVM 25) | 102 (63%) | 453 (103%) | 525 (108%) | 785 (99%) | 1994 (96%) | 2175 (107%) |
| concurrent - 11 (% of JVM 25) | 99 (61%) | 362 (83%) | 475 (97%) | 701 (88%) | 1136 (55%) | 1337 (66%) |
| concurrent - 17 (% of JVM 25) | 98 (61%) | 395 (90%) | 469 (96%) | 817 (103%) | 1926 (93%) | 2109 (104%) |
| concurrent - 21 (% of JVM 25) | 107 (66%) | 387 (88%) | 464 (95%) | 820 (103%) | 1785 (86%) | 1709 (84%) |
| concurrent - 25 (% of JVM 25) | 160 (100%) | 436 (100%) | 485 (100%) | 792 (100%) | 2062 (100%) | 2022 (100%) |
||
| transfer - 8 (% of JVM 25) | 100 (63%) | 449 (103%) | 527 (105%) | 795 (98%) | 1931 (97%) | 2091 (92%) |
| transfer - 11 (% of JVM 25) | 98 (62%) | 394 (91%) | 472 (94%) | 705 (87%) | 1123 (56%) | 1203 (53%) |
| transfer - 17 (% of JVM 25) | 95 (60%) | 384 (88%) | 464 (92%) | 813 (100%) | 1898 (96%) | 1725 (76%) |
| transfer - 21 (% of JVM 25) | 107 (67%) | 393 (90%) | 461 (92%) | 820 (101%) | 1879 (95%) | 1978 (87%) |
| transfer - 25 (% of JVM 25) | 158 (100%) | 432 (100%) | 500 (100%) | 805 (100%) | 1977 (100%) | 2260 (100%) |
||
| jctools - 8 (% of JVM 25) | 116 (70%) | 462 (105%) | 512 (101%) | 842 (104%) | 2155 (107%) | 2383 (123%) |
| jctools - 11 (% of JVM 25) | 112 (67%) | 394 (89%) | 469 (93%) | 706 (87%) | 1897 (94%) | 2133 (110%) |
| jctools - 17 (% of JVM 25) | 109 (66%) | 403 (91%) | 470 (93%) | 840 (104%) | 1916 (95%) | 2124 (109%) |
| jctools - 21 (% of JVM 25) | 123 (74%) | 399 (90%) | 469 (93%) | 860 (106%) | 1836 (91%) | 2211 (114%) |
| jctools - 25 (% of JVM 25) | 165 (100%) | 440 (100%) | 502 (100%) | 807 (100%) | 2008 (100%) | 1931 (100%) |
||
| textbook - 8 (% of JVM 25) | 97 (65%) | 268 (83%) | 351 (99%) | 439 (94%) | 841 (91%) | 1031 (94%) |
| textbook - 11 (% of JVM 25) | 94 (63%) | 227 (70%) | 300 (85%) | 355 (76%) | 872 (94%) | 943 (86%) |
| textbook - 17 (% of JVM 25) | 112 (76%) | 277 (86%) | 342 (97%) | 474 (101%) | 810 (87%) | 1024 (93%) |
| textbook - 21 (% of JVM 25) | 128 (87%) | 302 (94%) | 336 (95%) | 473 (101%) | 854 (92%) | 908 (82%) |
| textbook - 25 (% of JVM 25) | 147 (100%) | 321 (100%) | 352 (100%) | 465 (100%) | 923 (100%) | 1094 (100%) |
||
| blocking_array - 8 (% of JVM 25) | 98 (60%) | 275 (79%) | 382 (97%) | 450 (88%) | 835 (69%) | 1001 (69%) |
| blocking_array - 11 (% of JVM 25) | 96 (58%) | 237 (68%) | 342 (87%) | 381 (75%) | 828 (68%) | 1177 (81%) |
| blocking_array - 17 (% of JVM 25) | 115 (70%) | 353 (101%) | 385 (98%) | 518 (101%) | 1180 (98%) | 1300 (90%) |
| blocking_array - 21 (% of JVM 25) | 119 (73%) | 337 (97%) | 368 (94%) | 555 (109%) | 1027 (85%) | 1189 (82%) |
| blocking_array - 25 (% of JVM 25) | 163 (100%) | 347 (100%) | 390 (100%) | 508 (100%) | 1204 (100%) | 1441 (100%) |
||
| blocking_linked - 8 (% of JVM 25) | 85 (77%) | 311 (100%) | 353 (97%) | 465 (94%) | 761 (104%) | 801 (98%) |
| blocking_linked - 11 (% of JVM 25) | 79 (72%) | 277 (89%) | 327 (90%) | 438 (88%) | 571 (78%) | 672 (82%) |
| blocking_linked - 17 (% of JVM 25) | 87 (79%) | 267 (86%) | 332 (91%) | 503 (102%) | 692 (94%) | 839 (103%) |
| blocking_linked - 21 (% of JVM 25) | 98 (89%) | 279 (90%) | 332 (91%) | 472 (95%) | 694 (94%) | 761 (93%) |
| blocking_linked - 25 (% of JVM 25) | 109 (100%) | 308 (100%) | 361 (100%) | 493 (100%) | 731 (100%) | 812 (100%) |
||
| syncless - 8 (% of JVM 25) | 158 (88%) | 528 (102%) | 535 (102%) | 836 (97%) | 2118 (116%) | 2472 (134%) |
| syncless - 11 (% of JVM 25) | 150 (83%) | 452 (87%) | 478 (91%) | 737 (86%) | 1812 (99%) | 1938 (105%) |
| syncless - 17 (% of JVM 25) | 148 (82%) | 464 (90%) | 486 (93%) | 917 (107%) | 1778 (97%) | 1897 (103%) |
| syncless - 21 (% of JVM 25) | 175 (97%) | 469 (91%) | 480 (92%) | 873 (102%) | 1697 (93%) | 1720 (93%) |
| syncless - 25 (% of JVM 25) | 179 (100%) | 515 (100%) | 520 (100%) | 855 (100%) | 1816 (100%) | 1837 (100%) |
||
| serial - 8 (% of JVM 25) | 41 (89%) | 137 (102%) | 258 (103%) | 210 (92%) | 336 (105%) | 400 (106%) |
| serial - 11 (% of JVM 25) | 38 (82%) | 118 (88%) | 228 (91%) | 187 (82%) | 307 (96%) | 369 (98%) |
| serial - 17 (% of JVM 25) | 38 (82%) | 122 (91%) | 237 (94%) | 217 (96%) | 315 (98%) | 371 (98%) |
| serial - 21 (% of JVM 25) | 45 (97%) | 121 (90%) | 236 (94%) | 223 (98%) | 327 (102%) | 385 (102%) |
| serial - 25 (% of JVM 25) | 46 (100%) | 134 (100%) | 250 (100%) | 226 (100%) | 319 (100%) | 376 (100%) |

- In most cases, there is a sharp drop in the performance between Java 8 and 11. The underlying cause is unknown but it could be different default (as used by the tests) garbage collector settings.
- After Java 11 the performance improves gradually.
