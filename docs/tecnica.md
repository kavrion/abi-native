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
  (3 tests en `repos/abi-native`; package `abi-native`). `kernel` lo incluye
  siempre en su default `native-only` (`default = ["abi-native"]`); el
  dispatcher nativo del kernel (`repos/kernel/src/abi.rs`) implementa VERSION,
  EXIT, YIELD, TASK_SELF, CONSOLE_WRITE, TIME_MONOTONIC/TIME_REALTIME,
  HANDLE_CLOSE/DUP/INFO, CHANNEL_CREATE/SEND/RECV, EVENT_WAIT,
  VM_CREATE/MAP/UNMAP/PROTECT, FS_OPEN/READ/WRITE/STAT/READDIR y
  TIMER_CREATE/SET; solo `TASK_SPAWN` queda reservado con `KvError::NotSupported`
  (falta loader nativo validado y bootstrap de handles). El init nativo actual
  es una consola de línea en contexto kernel (`repos/kernel/src/native.rs`).
- El perfil Arch-compat activa explícitamente la feature `abi-linux` (y fija
  PID 1 a `AbiId::LINUX`); el build por defecto no enlaza `abi-linux`.
- Corte 2026-12-29: `kernel-services` (705 tests) ya no contiene semántica
  Linux de red, DRM/input, proceso/exec/señales/file caps, vistas, consola,
  poll/select, SysV IPC ni klog; está en `repos/abi-linux` (`seccomp/`,
  `signal_frame.rs`, `security_uapi/`, `linux_views/`, `dispatch/`) y se conecta
  mediante hooks/APIs neutrales y `CURRENT_ABI`. `abi-native` no cambia su
  contrato y mantiene 3 tests.
