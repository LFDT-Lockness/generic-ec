|                         | secp256k1 | secp256r1 | secp384r1 | secp521r1 | stark    | ed25519 | ed448    |
|-------------------------|-----------|-----------|-----------|-----------|----------|---------|----------|
| A+B                     | 313ns     | 478ns     | 1364ns    | 1389ns    | 524ns    | 220ns   | 1702ns   |
| \[k\]P                  | 54.5μs    | 148.9μs   | 620.8μs   | 872.3μs   | 157.5μs  | 35.0μs  | 597.0μs  |
| SmallFactorCheck        | 7ns       | 6ns       | 17ns      | 18ns      | 7ns      | 33833ns | 138853ns |
| EncodeCompressedPoint   | 6.9μs     | 22.3μs    | 174.6μs   | 89.4μs    | 14.7μs   | 3.7μs   | 13.0μs   |
| EncodeUncompressedPoint | 6.8μs     | 22.2μs    | 174.5μs   | 89.4μs    | 14.7μs   | 3.7μs   | 13.0μs   |
| DecodeCompressedPoint   | 6.7μs     | 7.3μs     | 31.6μs    | 28.8μs    | 2744.6μs | 4.2μs   | 54.5μs   |
| DecodeUncompressedPoint | 126ns     | 219ns     | 565ns     | 667ns     | 346ns    | 4204ns  | 54513ns  |
| a+b                     | 11ns      | 11ns      | 15ns      | 25ns      | 12ns     | 31ns    | 33ns     |
| a*b                     | 42ns      | 51ns      | 74ns      | 191ns     | 31ns     | 103ns   | 465ns    |
| inv(a)                  | 13.8μs    | 23.3μs    | 58.7μs    | 127.3μs   | 8.2μs    | 12.8μs  | 355.9μs  |
| RandomScalar            | 47ns      | 133ns     | 424ns     | 950ns     | 8099ns   | 142ns   | 1191ns   |
| EncodeScalarBE          | 12ns      | 12ns      | 57ns      | 126ns     | 24ns     | 5ns     | 16ns     |
| EncodeScalarLE          | 19ns      | 19ns      | 69ns      | 145ns     | 35ns     | 2ns     | 7ns      |
| DecodeScalarBE          | 8ns       | 8ns       | 97ns      | 235ns     | 2835ns   | 112ns   | 38ns     |
| DecodeScalarLE          | 12ns      | 12ns      | 100ns     | 245ns     | 2854ns   | 109ns   | 27ns     |
| BeBytesModOrder/32      | 28ns      | 27ns      | 119ns     | 243ns     | 2708ns   | 77ns    | 171ns    |
| LeBytesModOrder/32      | 26ns      | 26ns      | 119ns     | 242ns     | 2702ns   | 73ns    | 167ns    |
| BeBytesModOrder/64      | 45ns      | 128ns     | 414ns     | 245ns     | 8124ns   | 147ns   | 1028ns   |
| LeBytesModOrder/64      | 44ns      | 123ns     | 413ns     | 243ns     | 8120ns   | 140ns   | 1012ns   |
| BeBytesModOrder/128     | 172ns     | 270ns     | 612ns     | 930ns     | 13588ns  | 565ns   | 1691ns   |
| LeBytesModOrder/128     | 169ns     | 265ns     | 591ns     | 930ns     | 13597ns  | 544ns   | 1673ns   |
| BeBytesModOrder/512     | 668ns     | 1133ns    | 2059ns    | 3492ns    | 46324ns  | 2102ns  | 6252ns   |
| LeBytesModOrder/512     | 658ns     | 1116ns    | 2029ns    | 3477ns    | 46314ns  | 2043ns  | 6213ns   |
| ReduceBe/32             | 13ns      | 13ns      |           |           | 2831ns   | 62ns    |          |
| ReduceLe/32             | 12ns      | 12ns      |           |           | 2834ns   | 57ns    |          |
| ReduceBe/64             | 29ns      |           |           |           |          | 129ns   |          |
| ReduceLe/64             | 28ns      |           |           |           |          | 124ns   |          |
| ReduceBe/48             |           |           | 96ns      |           |          |         |          |
| ReduceLe/48             |           |           | 94ns      |           |          |         |          |
| ReduceBe/72             |           |           |           | 223ns     |          |         |          |
| ReduceLe/72             |           |           |           | 220ns     |          |         |          |
| ReduceBe/56             |           |           |           |           |          |         | 152ns    |
| ReduceLe/56             |           |           |           |           |          |         | 151ns    |
| ReduceBe/112            |           |           |           |           |          |         | 1.2μs    |
| ReduceLe/112            |           |           |           |           |          |         | 1.2μs    |
