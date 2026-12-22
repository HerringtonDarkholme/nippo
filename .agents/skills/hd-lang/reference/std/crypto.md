# Module `std.crypto`

Cryptography: digests, AES, authenticated ciphers and secure random bytes.

- [`Digest`](#Digest): The result of a hash, as bytes.

<a id="Digest"></a>
## `Digest`

```hd
pub struct Digest:
    pub bytes: List[u8]
```

The result of a hash, as bytes. Compare digests with `==`, which takes the same time wherever they differ.
See [std-crypto.digest-value](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/crypto.md#r-std-crypto.digest-value).

<a id="Digest.to_hex"></a>
### `Digest.to_hex`

```hd
pub fn to_hex(self) -> string
```

The digest as lowercase hex text, two digits per byte.
See [std-crypto.digest.to-hex](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/crypto.md#r-std-crypto.digest.to-hex).

Reference: [std.crypto](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/crypto.md)
