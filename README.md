# 🎙️ Simple VC

![Rust](https://img.shields.io/badge/Rust-CE422B?logo=rust&logoColor=white) ![WebRTC](https://img.shields.io/badge/WebRTC-333333?logo=webrtc&logoColor=white) ![Axum](https://img.shields.io/badge/Axum-000000?logo=rust&logoColor=white) ![Tailwind CSS](https://img.shields.io/badge/Tailwind%20CSS-06B6D4?logo=tailwindcss&logoColor=white) ![Browser](https://img.shields.io/badge/Browser-Compatible-4285F4?logo=googlechrome&logoColor=white)

**Simple VC** es una aplicación de comunicación de voz y texto **P2P híbrida**, ultraligera y de bajo consumo, diseñada para gamers que necesitan rendimiento sin sacrificar calidad.

![Demo del Dashboard](./img/captura.png)

## ⚠️ Nota de Estado

Este proyecto está en **desarrollo activo**. La versión actual ofrece comunicación P2P basada en WebRTC con un servidor de señalización ligero construido en Rust.

> **Próximamente:** Migración a Svelte con empaquetado nativo en Tauri para una aplicación de escritorio con menos de 100MB de RAM.

## ✨ Características

- **🎵 Voz en Tiempo Real:** Comunicación P2P con WebRTC y códec Opus para máxima calidad y latencia mínima.
- **💬 Chat de Texto:** Mensajería instantánea integrada en la misma interfaz.
- **⚡ Ultra Ligero:** Consumo mínimo de recursos, optimizado para hardware antiguo y conexiones inestables.

## 🛠️ Stack Tecnológico

El proyecto utiliza tecnologías modernas optimizadas para rendimiento:

- **Backend (Signaling Server):** Rust con Axum y Tokio
- **Protocolo de Voz:** WebRTC nativo con códec Opus
- **Frontend:** HTML + Tailwind CSS + Vanilla JavaScript
- **Comunicación:** P2P directo (sin intermediarios de audio)

## 📂 Estructura del Proyecto

```text
Simple VC/
├── 📂 server/               # Backend - Servidor de Señalización
│   ├── src/
│   │   └── main.rs          # Núcleo del servidor en Rust
│   ├── Cargo.toml           # Dependencias
│   └── target/              # (Se crea solo) Compilados
│
├── 📂 app/                  # Frontend - Cliente Web
│   └── index.html           # Interfaz del usuario
│
└── README.md                # Este archivo
```

## 🚀 Instalación y Uso

### Requisitos Previos

- [Rust](https://www.rust-lang.org/tools/install) (última versión estable)
- Un navegador moderno compatible con WebRTC (Chrome, Firefox, Edge, Safari)

### Pasos para Iniciar

1. **Levantar el Servidor:**

```bash
cd server
cargo run
```

El servidor estará disponible en `http://localhost:3000`

2. **Abrir el Cliente:**

Abre el archivo `app/index.html` en tu navegador:

```bash
cd app
# Abre index.html en tu navegador (o usa un servidor local)
python -m http.server 8000  # Python 3
# O simplemente: firefox index.html
```

3. **Conectar:**

- Ingresa tu nickname
- ¡Comienza a comunicarte!

---

Desarrollado por **[Coyak](https://github.com/Coyak)**