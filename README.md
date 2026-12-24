<div align="center">

# 🕒 rustyclock

**Tu escritorio, con la hora y tu música a la vista.**<br>
*Your desktop, with the time and your music in sight.*

![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)
![Rust](https://img.shields.io/badge/Made_with-Rust-B7410E)

![rustyclock mostrando la hora y la música](image.png)

[⬇️ Descargar / Download](https://github.com/G30vamv/rustyclock/releases) · [🇬🇧 English](#english) · [🇪🇸 Español](#español)

</div>

---

## English

Hi! rustyclock is a small, pretty clock that lives on your desktop. Your other apps open on top of it, and it stays out of your way. The app itself is in Spanish.

### ✨ What it does

- 🕒 Live time and date, with big, clean numbers
- 🎵 Shows what's playing, with cover art and progress
- 🎨 8 gradient themes, plus sizes and transparency
- 🪄 Subtle animations
- 🚀 Can start with Windows

### 🖱️ How to use it

Download `rustyclock.exe` and open it. **Left drag** to move it, **right click** for the menu. Windows may warn you because the app isn't signed.

### 📊 Before and now

| | Before (no music) | Now (music on) |
|---|---|---|
| Private RAM | 2.9 MB | 5.6 MB |
| Working set | 19.3 MB | 31.4 MB |
| CPU | 0.026 % | 0.001 % |
| GPU | No usage registered | 0.000 % |

The music feature uses a bit more memory. Each column is a 1-minute test on one Windows 11 PC, so your numbers may differ.

---

## Español

¡Hola! rustyclock es un reloj pequeño y bonito que vive en tu escritorio. Tus otras apps se abren encima y él no estorba.

### ✨ Qué hace

- 🕒 Hora y fecha en vivo, con números grandes y limpios
- 🎵 Muestra lo que suena, con portada y progreso
- 🎨 8 temas con degradado, además de tamaños y transparencia
- 🪄 Animaciones sutiles
- 🚀 Puede arrancar con Windows

### 🖱️ Cómo se usa

Descarga `rustyclock.exe` y ábrelo. **Arrastra con clic izquierdo** para moverlo y usa **clic derecho** para el menú. Windows puede mostrar un aviso porque la app no está firmada.

### 📊 Antes y ahora

| | Antes (sin música) | Ahora (con música) |
|---|---|---|
| RAM privada | 2.9 MB | 5.6 MB |
| RAM total | 19.3 MB | 31.4 MB |
| CPU | 0.026 % | 0.001 % |
| GPU | Sin uso registrado | 0.000 % |

La función de música usa un poco más de memoria. Cada columna es una prueba de 1 minuto en un PC con Windows 11, así que tus números pueden variar.

---

## 🛠️ Compilar / Build

```bash
cargo run --release
```