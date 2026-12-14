## v0.3.2
* Add Ed448 curve [#100]

[#100]: https://github.com/LFDT-Lockness/generic-ec/pull/100

## v0.3.1
* Add secp521r1 curve [#99]
* Improve efficiency of `random_vartime`, the method that uses rejection sampling to generate
  a random a scalar, for stark curve. Probability of rejection on that curve was \~31/32, which
  required to read 1000+ bytes on average from the source of randomness to generate one random
  scalar. Probability of rejection was reduced to \~1/2, so now we read 64 bytes on average from the
  PRNG. [#99]
* Update security parameters used for secp384r1 curve to be consistent with target 192-bit security
  level [#99]

  Note: this change is breaking in regard to secp384r1 scalar generation and hash to scalar, they
  will produce different results on different minor versions of the library.
  
  No breaking changes in `generic-ec` API.
  
  There's a breaking change in `generic-ec-curves` API: `FromUniformBytes` implementation for
  `RustCryptoScalar<p384::NistP384>` used to have `type Bytes = [u8; 64]`, which was increased to
  `[u8; 72]`.
  
  Given the insignificant scale of breaking change in overall library, we prefered the security
  parameters fix to be propagated through minor release.

[#99]: https://github.com/LFDT-Lockness/generic-ec/pull/99

## v0.3.0
* Add secp384r1 curve [#59]
* Update `generic-ec-core` to v0.3 [#55]

[#55]: https://github.com/LFDT-Lockness/generic-ec/pull/55
[#59]: https://github.com/LFDT-Lockness/generic-ec/pull/59

## v0.2.4
* Implement `NoInvalidPoints` for prime order curves [#50]

[#50]: https://github.com/LFDT-Lockness/generic-ec/pull/50

## v0.2.3
* Fix double header menu issue on docs.rs [#49]

[#49]: https://github.com/LFDT-Lockness/generic-ec/pull/49

## v0.2.2
* Update links, add info about our discord [#44]

[#44]: https://github.com/LFDT-Lockness/generic-ec/pull/44

## v0.2.1
* Fix using wrong feature in conditional compilation that could cause compilation error [#36]

[#36]: https://github.com/LFDT-Lockness/generic-ec/pull/36

## v0.2.0
* Optimize `Scalar::from_{be|le}_bytes_mod_order` [#34]

[#34]: https://github.com/LFDT-Lockness/generic-ec/pull/34

## v0.1.5
* Provide `Additive::double` implementation for secp256k1, secp256r1, and stark curves [#29]

[#29]: https://github.com/LFDT-Lockness/generic-ec/pull/29

## v0.1.4

All changes prior to this version weren't documented
