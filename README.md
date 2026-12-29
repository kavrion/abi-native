# abi-native

Personalidad por defecto de Kavrion: **Kavrion Native ABI 1 (KNA-1)**.

Este crate es la ruta nativa directa del kernel. Envuelve el dispatcher KNA-1
del kernel en un adaptador `AbiPersonality` con descriptor estático, sin
dependencias de Linux ni de la capa de compatibilidad `abi-linux`. Los errores
se devuelven como estados negativos propios de `kavrion-abi` (`KvError`), nunca
como `-errno`.

## Estado

- Fase 2/3 del refactor ABI: contrato neutral (`kavrion-abi`) y adaptador
  nativo (`abi-native`, repositorio `repos/abi-native`) con 3 tests de host de
  descriptor, features KNA vigentes, enrutado de registros y códigos de estado.
- Es la personalidad default de `kernel` (`default = ["abi-native"]`,
  `native-only`); sin la feature `abi-linux`, `init.rs` ejecuta el init nativo
  `repos/kernel/src/native.rs` y el default de tareas de `kernel-services` es
  `AbiId::NATIVE`.
- El dispatcher KNA-1 del kernel cubre handles, canales, eventos, VM con W^X,
  FS básico por handles y timers además de `VERSION`/`TASK_SELF`/`YIELD`/
  `EXIT`/consola/tiempo; `TASK_SPAWN` queda reservado con `NotSupported`.
- La ABI Linux vive fuera de este crate, en `abi-linux` (opcional, no default;
  el perfil Arch-compat la activa con la feature `abi-linux`).
- Corte 2026-12-29: los servicios neutrales (`kernel-services`, 703 tests)
  exponen hooks/codecs/APIs ABI neutrales y cache `CURRENT_ABI` sin semántica
  Linux; tras la pasada de extracción/neutralización, `abi-linux` concentra la
  uAPI/políticas/codecs Linux y `kernel-core` usa `Strict` por defecto
  (`AllowUser` solo lo instala `abi-linux`). `abi-native` no instala hooks Linux,
  sigue dependiendo solo de `kavrion-abi` y mantiene 3 tests.

## Build y tests

```bash
source scripts/env.sh
cargo test -p abi-native --offline
```

Documentación: [docs/README.md](docs/README.md).

Licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; ver
[LICENSE](LICENSE), [LICENSE-GPL-3.0](LICENSE-GPL-3.0) y
[COMMERCIAL.md](COMMERCIAL.md).
