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
- Corte 2026-12-29: `kernel-services` (703 tests) ya no contiene semántica
  Linux de red, DRM/input, proceso/exec/señales/file caps, vistas, consola,
  poll/select, SysV IPC ni klog; está en `repos/abi-linux` (`seccomp/`,
  `signal_frame.rs`, `security_uapi/`, `linux_views/`, `dispatch/`) y se conecta
  mediante hooks/APIs neutrales y `CURRENT_ABI`. Tras la pasada de
  extracción/neutralización, `abi-linux` (811 tests default = 50 contrato + 761
  adaptador) posee la tabla CFS/nice, parseo ELF64, `F_SEAL_*`, hooks de montaje
  y layout Linux, master/auth/VT DRM, mapeo rtnetlink, parser `uevent`, device
  numbers, credenciales, wait status, eventfd, namespaces, `BLK*` y
  `pending_address_writer`; `kernel-core` usa `Strict` por defecto y `AllowUser`
  solo lo instala `abi-linux/src/linux_entry.rs`; no hay wrapper `plan_main` de
  producción ni catálogos Linux en `repos/fs` (fallbacks neutrales vacíos) ni
  tablas rtnetlink en `repos/net` (modelo neutral en `network`/`netlink::route`).
  La deuda residual honesta queda acotada en servicios (sesión/tty/fork POSIX,
  DAC chmod/chown, opciones tmpfs, rutas/sysfs DRM, `ping_group_range`,
  comentarios UTS y catálogo devfs de test-support) y `kernel-fs` (codec
  9P2000.L en `ninep/wire.rs` y comentarios de vistas). `abi-native` no cambia
  su contrato y mantiene 3 tests.
