# this-convert

Conversor de imágenes simple escrito en Rust usando el crate [`image`](https://crates.io/crates/image).

Actualmente convierte `prueba.png` a formato **WebP** (`prueba.webp`) en el mismo directorio.

## Requisitos

- Rust (edición 2024)
- Cargo

## Uso

Coloca una imagen llamada `prueba.png` en la raíz del proyecto y ejecuta:

```
cargo run
```

Salida esperada:

```
Listo: prueba.webp
```