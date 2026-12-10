|                         | secp256k1 | secp256r1 | secp384r1 | secp521r1 | stark    | ed25519 |
|-------------------------|-----------|-----------|-----------|-----------|----------|---------|
| A+B                     | 295ns     | 453ns     | 1281ns    | 1315ns    | 633ns    | 203ns   |
| \[k\]P                  | 51.4μs    | 140.9μs   | 586.5μs   | 824.2μs   | 191.4μs  | 36.7μs  |
| SmallFactorCheck        | 7ns       | 6ns       | 17ns      | 16ns      | 8ns      | 36468ns |
| EncodeCompressedPoint   | 6.4μs     | 21.0μs    | 164.8μs   | 84.2μs    | 13.9μs   | 3.5μs   |
| EncodeUncompressedPoint | 6.5μs     | 21.0μs    | 165.0μs   | 84.2μs    | 13.9μs   | 3.5μs   |
| DecodeCompressedPoint   | 6.3μs     | 6.9μs     | 29.9μs    | 27.2μs    | 2464.7μs | 4.0μs   |
| DecodeUncompressedPoint | 119ns     | 207ns     | 528ns     | 624ns     | 323ns    | 3965ns  |
| a+b                     | 11ns      | 11ns      | 15ns      | 23ns      | 11ns     | 27ns    |
| a*b                     | 40ns      | 49ns      | 70ns      | 180ns     | 30ns     | 97ns    |
| inv(a)                  | 13.0μs    | 22.0μs    | 55.4μs    | 119.4μs   | 7.7μs    | 12.1μs  |
| RandomScalar            | 45ns      | 127ns     | 401ns     | 903ns     | 7716ns   | 130ns   |
| EncodeScalarBE          | 11ns      | 11ns      | 54ns      | 118ns     | 23ns     | 5ns     |
| EncodeScalarLE          | 18ns      | 18ns      | 65ns      | 136ns     | 33ns     | 2ns     |
| DecodeScalarBE          | 8ns       | 8ns       | 89ns      | 224ns     | 2782ns   | 108ns   |
| DecodeScalarLE          | 12ns      | 12ns      | 92ns      | 229ns     | 2678ns   | 103ns   |
| BeBytesModOrder/32      | 27ns      | 26ns      | 112ns     | 229ns     | 2556ns   | 71ns    |
| LeBytesModOrder/32      | 26ns      | 26ns      | 110ns     | 229ns     | 2555ns   | 68ns    |
| BeBytesModOrder/64      | 42ns      | 118ns     | 391ns     | 231ns     | 7678ns   | 137ns   |
| LeBytesModOrder/64      | 41ns      | 113ns     | 387ns     | 229ns     | 7674ns   | 129ns   |
| BeBytesModOrder/128     | 162ns     | 252ns     | 561ns     | 880ns     | 12838ns  | 518ns   |
| LeBytesModOrder/128     | 158ns     | 249ns     | 557ns     | 874ns     | 12828ns  | 500ns   |
| BeBytesModOrder/512     | 632ns     | 1059ns    | 1933ns    | 3298ns    | 43737ns  | 1928ns  |
| LeBytesModOrder/512     | 619ns     | 1051ns    | 1917ns    | 3281ns    | 43750ns  | 1868ns  |
| ReduceBe/32             | 12ns      | 12ns      |           |           | 2771ns   | 56ns    |
| ReduceLe/32             | 12ns      | 12ns      |           |           | 2772ns   | 52ns    |
| ReduceBe/64             | 27ns      |           |           |           |          | 120ns   |
| ReduceLe/64             | 27ns      |           |           |           |          | 114ns   |
| ReduceBe/48             |           |           | 89ns      |           |          |         |
| ReduceLe/48             |           |           | 87ns      |           |          |         |
| ReduceBe/72             |           |           |           | 211ns     |          |         |
| ReduceLe/72             |           |           |           | 209ns     |          |         |
