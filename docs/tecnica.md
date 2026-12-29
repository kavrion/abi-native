# abi-native — técnica

## Propósito

`abi-native` es la personalidad ABI por defecto del kernel Kavrion. Implementa
`kavrion_abi::AbiPersonality` para `AbiId::NATIVE` y conecta el dispatcher
KNA-1 del kernel con la tabla de syscalls versionada de `kavrion-abi`.

## Contrato

- Entrada x86_64: `syscall` con número en `rax`, argumentos en
  `rdi, rsi, rdx, r10, r8, r9` y resultado en `rax`. aarch64 usará `svc #0`
  con número en `x8`, argumentos `x0..x5` y resultado en `x0`.
- Retorno: `i64`; valores no negativos son éxito y los negativos son
  `KvError::as_status()` (rango propio `-0x1000_0000 - code`, distinto de
  `-errno` Linux).
- Descriptor: `AbiDescriptor::NATIVE` (`id = NATIVE`, nombre `kna-1`,
  `abi_major = 1`, `abi_minor = 0`, capabilities `NATIVE`,
  `HANDLE_TRANSFER`, `COEXISTENT`).
- Sin estado global ni allocations en el adaptador: solo guarda un puntero a
  función del dispatcher.

## API pública

- `NativeSyscallHandler = fn(u64, u64, u64, u64, u64, u64, u64) -> i64`.
- `NativePersonality::new(handler)`.
- `NativePersonality::descriptor()`.
- `NativePersonality::error_value(KvError) -> i64`.
- `impl AbiPersonality for NativePersonality`.

## Seguridad y rendimiento

- La frontera KNA-1 traduce errores semánticos neutrales a códigos propios;
  nunca expone valores `errno` ni semántica POSIX.
- Una tarea con `AbiId::NATIVE` no puede despachar syscalls de `LINUX`; el
  registro del kernel selecciona el adaptador por personalidad.
- El adaptador es `Copy` y `Send + Sync` por construcción (puntero a función +
  descriptor estático), sin locks ni asignaciones.

## Estado y límites

- Fase 2/3 del refactor: contrato y adaptador listos y testeados en host
  (2 tests en `repos/abi-native`; package `abi-native`). `kernel` lo incluye
  siempre en su default `native-only` (`default = ["abi-native"]`); el dispatcher
  nativo real del kernel implementa `VERSION`, `TASK_SELF`, `YIELD` y `EXIT`, y
  devuelve `KvError::NotSupported` para el resto; los servicios neutrales de
  handles, VM, IPC y FS se conectan en fases posteriores. El init nativo actual
  es una consola de línea en contexto kernel (`repos/kernel/src/native.rs`).
- El perfil Arch-compat activa explícitamente la feature `abi-linux` (y fija
  PID 1 a `AbiId::LINUX`); el build por defecto no enlaza `abi-linux`.
- Corte 2026-12-29: `kernel-services` (779 tests) ya no contiene seccomp,
  frame de señal, señales Linux ni codecs de inotify/waitid; están en
  `repos/abi-linux` (`seccomp/`, `signal_frame.rs`, `dispatch/`) y se conectan
  mediante hooks neutrales y `CURRENT_ABI`. `abi-native` no cambia su contrato
  ni sus 2 tests.
