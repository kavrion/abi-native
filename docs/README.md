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
  `#![forbid(unsafe_code)]`; 2 tests de host.
- Corte 2026-12-29: `kernel-services` (779 tests) expone hooks/codecs neutros y
  cache `CURRENT_ABI`; la personalidad Linux instala sus hooks con
  `abi-linux::dispatch::install_kernel_hooks()` y `abi-native` sigue aislada de
  `abi-linux`.
