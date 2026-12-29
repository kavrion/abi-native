# abi-native — estructura

```text
repos/abi-native/
├── Cargo.toml          # package abi-native; dependencia: kavrion-abi (neutral, sin deps)
├── README.md
├── docs/
│   ├── README.md
│   ├── tecnica.md
│   └── estructura.md
└── src/
    └── lib.rs          # NativePersonality + tests de contrato
```

## Responsabilidad por archivo

| Archivo | Responsabilidad |
|---|---|
| `src/lib.rs` | Adaptador `NativePersonality` (`AbiPersonality`), descriptor KNA-1, conversión de errores a estado KNA-1 y tests de host. |

## Dónde añadir código

- Helpers puros de syscalls KNA-1 que no necesiten el estado del kernel:
  nuevos módulos en `src/` (por dominio, p. ej. `syscall/`, `ipc/`) con
  archivos de responsabilidad única y `tests` junto al módulo.
- El dispatcher que toca el estado del kernel vive en `repos/kernel/src/abi.rs`
  (composición), no aquí.
- No añadir dependencias de Linux, `abi-linux`, `kernel-core` ni servicios:
  `abi-native` solo depende de `kavrion-abi`.
- No añadir `unsafe`, `unwrap`/`expect` ni `todo!`/`unimplemented!`.
- Límite orientativo: 300–500 líneas por archivo (máximo revisable 700).
