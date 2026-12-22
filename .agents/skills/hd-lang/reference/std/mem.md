# Module `std.mem`

Moving values in and out of places: `replace`, `swap` and `take`.

- [`replace`](#replace): Puts `value` in the place `dest` refers to and gives back the value it held.
- [`swap`](#swap): Exchanges the values of the two places.
- [`take`](#take): Gives back the value of the place `dest` refers to, leaving `T::default()` there.

<a id="replace"></a>
## `replace`

```hd
pub fn replace[T](dest: &mut T, value: T) -> T
```

Puts `value` in the place `dest` refers to and gives back the value it held.
See [std-mem.replace](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/mem.md#r-std-mem.replace).

<a id="swap"></a>
## `swap`

```hd
pub fn swap[T](a: &mut T, b: &mut T) -> void
```

Exchanges the values of the two places.
See [std-mem.swap](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/mem.md#r-std-mem.swap).

<a id="take"></a>
## `take`

```hd
pub fn take[T < Default](dest: &mut T) -> T
```

Gives back the value of the place `dest` refers to, leaving `T::default()` there.
See [std-mem.take](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/mem.md#r-std-mem.take).

Reference: [std.mem](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/mem.md)
