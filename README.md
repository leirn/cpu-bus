# cpu-bus

Bus and CPU traits shared by the `cpu-*` emulator cores (`no_std`):

| Trait | For |
|---|---|
| `Bus8` | 8-bit data, 16-bit addresses: 6502, Z80, SM83 |
| `IoBus` | separate I/O port space (Z80 `IN`/`OUT`) |
| `Bus16` | 16-bit big-endian data, 24/32-bit addresses: 68000 |
| `Cpu<B>` | common driver interface: `reset`, `step`, `cycles` |

A CPU core only talks to its machine through these traits, so the same core
can be reused in several machines. Each CPU crate may extend them with what
is specific to it (interrupt lines, interrupt acknowledge...).

The timing rule: the CPU reports every cycle it spends, either through an
access or through `tick`. A machine that needs cycle accuracy advances its
other components from there.

Used by [cpu-6502](https://github.com/leirn/cpu-6502),
[cpu-z80](https://github.com/leirn/cpu-z80),
[cpu-sm83](https://github.com/leirn/cpu-sm83) and
[cpu-m68k](https://github.com/leirn/cpu-m68k).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
