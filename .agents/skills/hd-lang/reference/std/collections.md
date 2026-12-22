# Module `std.collections`

Collections: `List`, `Map`, `Set`, `Deque`, `Heap` and spans.

- [`List`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.type): re-export of `std.collections.list.List`
- [`ListIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.iter): re-export of `std.collections.list.ListIter`
- [`ListIterMut`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.iter-mut): re-export of `std.collections.list.ListIterMut`
- [`ListDrain`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.drain): re-export of `std.collections.list.ListDrain`
- [`ListIntoIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.into-iter): re-export of `std.collections.list.ListIntoIter`
- [`counts`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.counts): re-export of `std.collections.list.counts`
- [`list_extend_run`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.list.literal): re-export of `std.collections.list.list_extend_run`
- [`Map`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.type): re-export of `std.collections.map.Map`
- [`MapIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.iter-key-refs): re-export of `std.collections.map.MapIter`
- [`MapIterMut`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.iter-mut-key-refs): re-export of `std.collections.map.MapIterMut`
- [`MapKeys`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.keys.ref-cursor): re-export of `std.collections.map.MapKeys`
- [`MapValues`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.values.cursor): re-export of `std.collections.map.MapValues`
- [`MapDrain`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.drain): re-export of `std.collections.map.MapDrain`
- [`MapIntoIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.map.into-iter): re-export of `std.collections.map.MapIntoIter`
- [`Span`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.span.type): re-export of `std.collections.span.Span`
- [`SpanMut`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.span-mut.type): re-export of `std.collections.span.SpanMut`
- [`SpanIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.span.cursor): re-export of `std.collections.span.SpanIter`
- [`Deque`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.deque.collect-surface): re-export of `std.collections.deque.Deque`
- [`DequeBorrowIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.deque.iter.borrow): re-export of `std.collections.deque.DequeBorrowIter`
- [`DequeDrain`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.deque.drain): re-export of `std.collections.deque.DequeDrain`
- [`DequeIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.deque.iter): re-export of `std.collections.deque.DequeIter`
- [`Set`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.operation-surface.parity): re-export of `std.collections.set.Set`
- [`SetIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.iter): re-export of `std.collections.set.SetIter`
- [`SetIntoIter`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.iter.consume): re-export of `std.collections.set.SetIntoIter`
- [`Union`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.union.ref-type): re-export of `std.collections.set.Union`
- [`Intersection`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.intersection.ref-type): re-export of `std.collections.set.Intersection`
- [`Difference`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.difference.ref-type): re-export of `std.collections.set.Difference`
- [`SymmetricDifference`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.symmetric-difference.ref-type): re-export of `std.collections.set.SymmetricDifference`
- [`SetDrain`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.set.drain.type): re-export of `std.collections.set.SetDrain`
- [`Heap`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.heap.surface-borrowed): re-export of `std.collections.heap.Heap`
- [`HeapDrain`](https://github.com/HerringtonDarkholme/hd-lang/blob/v0.0.12/spec/std/collections.md#r-std-collections.heap.drain): re-export of `std.collections.heap.HeapDrain`

