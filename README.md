# Rust - Ejercicios

Repositorio para aprender Rust con ejercicios pequeños y organizados.

## Estructura

```
src/
├── main.rs           # Ejercicio principal
└── bin/
    ├── ejercicio1.rs
    ├── ejercicio2.rs
    └── ejercicio3.rs
```

## Crear un nuevo ejercicio

1. Crea un archivo en `src/bin/`
```bash
touch src/bin/mi_ejercicio.rs
```

2. Escribe tu código
```rust
fn main() {
    println!("Mi primer ejercicio");
}
```

## Ejecutar

```bash
# Ejecutar main.rs
cargo run

# Ejecutar un ejercicio específico
cargo run --bin ejercicio1
cargo run --bin ejercicio2

# Ejecutar y mostrar salida rápidamente
cargo run --release --bin ejercicio1
```

## Compilar sin ejecutar

```bash
cargo build          # Debug
cargo build --release  # Optimizado
```

## Listar todos los binarios

```bash
ls src/bin/
```