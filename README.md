# rustyclock

## English

A lightweight desktop clock for Windows 11, written in Rust with no external crates.

- Stays pinned to the desktop, with other apps on top
- Live time, date and seconds bar
- Themes, sizes, transparency, 12/24 h and start with Windows
- Right click for the menu, left drag to move it

**Download:** get `rustyclock.exe` from [Releases](https://github.com/G30vamv/rustyclock/releases).

**Build:** `cargo run --release`

### Resource usage

Measured over 1 minute at idle on my Windows 11 PC:

| Resource | Result |
|---|---|
| Private RAM | 2.9 MB |
| Working set | 19.3 MB |
| CPU (whole PC) | 0.026 % |
| CPU (one core) | 0.31 % |
| Disk and other I/O | 0 KB |
| Threads / handles | 2 / 158 |

## Español

Un reloj de escritorio ligero para Windows 11, hecho en Rust sin librerías externas.

- Se queda pegado al escritorio, con las otras apps encima
- Hora en vivo, fecha y barra de segundos
- Temas, tamaños, transparencia, 12/24 h y arranque con Windows
- Clic derecho para el menú, arrastra con clic izquierdo para moverlo

**Descarga:** baja `rustyclock.exe` desde [Releases](https://github.com/G30vamv/rustyclock/releases).

**Compilar:** `cargo run --release`

### Uso de recursos

Medido durante 1 minuto en reposo en mi PC con Windows 11:

| Recurso | Resultado |
|---|---|
| RAM privada | 2.9 MB |
| RAM total | 19.3 MB |
| CPU (todo el PC) | 0.026 % |
| CPU (un núcleo) | 0.31 % |
| Disco y otra E/S | 0 KB |
| Hilos / handles | 2 / 158 |
