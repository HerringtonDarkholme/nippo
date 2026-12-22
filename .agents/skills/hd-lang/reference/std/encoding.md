# Module `std.encoding`

Data formats: JSON, hex and base64, and the format-neutral serialization opt-in.

- [`DecodeError`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/encoding.md#r-std-encoding.error.declared): re-export of `std.encoding.codec.DecodeError`
- `InlineFactory`: re-export of `std.encoding.inline_keys.InlineFactory`
- `InlineFields`: re-export of `std.encoding.inline_keys.InlineFields`
- `InlineShape`: re-export of `std.encoding.inline_keys.InlineShape`
- [`Flatten`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.Flatten`
- [`flatten`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.flatten.fact): re-export of `std.encoding.serde.flatten`
- [`Rest`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.Rest`
- [`rest`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.rest.fact): re-export of `std.encoding.serde.rest`
- [`UnixSeconds`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.UnixSeconds`
- [`unix_seconds`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.unix_seconds`
- [`Rename`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.rename.variant-fact): re-export of `std.encoding.serde.Rename`
- [`rename`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.rename.variant-fact): re-export of `std.encoding.serde.rename`
- [`SkipNone`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.skip-none.fact.phantom): re-export of `std.encoding.serde.SkipNone`
- [`skip_none`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.skip-none.constructor): re-export of `std.encoding.serde.skip_none`
- [`Skip`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.skip.fact): re-export of `std.encoding.serde.Skip`
- [`skip`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.skip.constructor): re-export of `std.encoding.serde.skip`
- [`RenameCase`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.rename-all.styles): re-export of `std.encoding.serde.RenameCase`
- [`RenameAll`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.rename-all.fact): re-export of `std.encoding.serde.RenameAll`
- [`rename_all`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.rename-all.constructor): re-export of `std.encoding.serde.rename_all`
- [`EnumTagging`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.enum-tagging.fact): re-export of `std.encoding.serde.EnumTagging`
- [`tag`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.enum-tagging.constructors): re-export of `std.encoding.serde.tag`
- [`untagged`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.enum-tagging.constructors): re-export of `std.encoding.serde.untagged`
- [`member_name`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.member-name.precedence): re-export of `std.encoding.serde.member_name`
- [`Serialize`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.Serialize`
- [`Deserialize`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.Deserialize`
- [`read_parsed`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.read-parsed.decl): re-export of `std.encoding.serde.read_parsed`
- [`MapKeyValue`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.map-key.value): re-export of `std.encoding.serde.MapKeyValue`
- [`MapKey`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md#r-std-serde.map-key.trait): re-export of `std.encoding.serde.MapKey`
- [`Serializer`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.Serializer`
- [`ValueKind`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.ValueKind`
- [`Deserializer`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/serde.md): re-export of `std.encoding.serde.Deserializer`

