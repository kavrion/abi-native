# abi-native — documentación

Índice de la documentación de la personalidad nativa KNA-1.

| Documento | Contenido |
|---|---|
| [tecnica.md](tecnica.md) | Contrato, API pública, estado y límites. |
| [estructura.md](estructura.md) | Árbol de `src/`, responsabilidades y dónde ampliar. |

## Estado

- Contrato neutral en `repos/abi` (`kavrion-abi`).
- Adaptador nativo `NativePersonality` en `src/lib.rs` (repositorio
  `repos/abi-native`, package `abi-native`).
- Crate sin dependencias externas, `no_std` fuera de tests y
  `#![forbid(unsafe_code)]`; 3 tests de host (`KnaVersion`/features incluidas).
- Corte 2026-12-29: `kernel-services` (703 tests) expone hooks/codecs/APIs
  neutrales y cache `CURRENT_ABI` sin semántica Linux; la personalidad Linux
  (811 tests default = 50 contrato + 761 adaptador) instala sus políticas con
  `abi-linux::dispatch::install_kernel_hooks()` y sus vistas con
  `abi-linux::linux_views::install()`, y concentra uAPI/codecs como rtnetlink,
  `F_SEAL_*`, DRM master/auth, prioridad CFS, ELF64, `uevent` y device numbers.
  `kernel-core` usa `Strict` por defecto (`AllowUser` solo lo instala
  `abi-linux/src/linux_entry.rs`), no hay wrapper `plan_main` de producción ni
  catálogos Linux en `repos/fs` (fallbacks neutrales vacíos) ni tablas rtnetlink
  en `repos/net` (modelo neutral). La deuda residual honesta queda en servicios
  y `kernel-fs` según `repos/abi/docs/estado.md`; `abi-native` sigue aislada de
  `abi-linux` y mantiene 3 tests.
