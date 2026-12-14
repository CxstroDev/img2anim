<p align="center">
  <b>🇪🇸 Español</b> | <a href="README_EN.md">🇬🇧 English</a>
</p>

# img2anim

> Convierte cualquier imagen estática en una animación de dibujo a mano en tiempo real — 100% offline, optimizado para CPU y multiplataforma.

[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Made with Rust](https://img.shields.io/badge/backend-Rust-orange.svg)](https://www.rust-lang.org/)
[![Made with Tauri](https://img.shields.io/badge/framework-Tauri%202-24C8DB.svg)](https://tauri.app/)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)]()

**img2anim** es una aplicación de escritorio ligera que transforma una imagen estática en una suave animación de "dibujo", como si un bolígrafo estuviera trazando los contornos y luego rellenando los colores en tiempo real. Sin nube, sin necesidad de GPU, sin rastreadores. Solo tu CPU y un bolígrafo.

<!-- 
  🎬 Añade un GIF de demostración aquí después de tu primer lanzamiento.
  Ejemplo: ![Demo](docs/demo.gif)
-->

---

## ✨ Características

- 🖊️ **Efecto de boceto realista** — el bolígrafo traza primero los contornos de la imagen y luego rellena el interior con una animación de inundación orgánica.
- 🎨 **Color o blanco y negro** — mantén los colores originales de tu imagen o renderízala como tinta pura.
- 💾 **Múltiples formatos de exportación** — GIF, MP4 (H.264) y WebM (VP9).
- ⚡ **Rendimiento centrado en la CPU** — el pipeline está paralelizado con `rayon`, aprovechando cada núcleo disponible.
- 📴 **100% offline** — sin internet, sin cuentas, sin telemetría.
- 🖥️ **Multiplataforma** — compatible con Windows (principal), macOS y Linux gracias a Tauri.
- 🎯 **Vista previa en tiempo real** — observa la animación generada dentro de la app antes de guardarla.

---

## 🖼️ ¿Cómo funciona?

El pipeline de animación está escrito completamente en **Rust** y se ejecuta de forma nativa:

1. **Carga y aplanado** — la imagen se carga, se redimensiona a una dimensión máxima y la transparencia se aplana sobre un fondo blanco.
2. **Binarización** — cada píxel se clasifica como "tinta" o "papel" usando un umbral configurable (con opción de invertir).
3. **Separación de bordes e interior** — los píxeles del contorno se separan del interior sólido mediante una comprobación de 8 vecinos.
4. **Orden del boceto** — el bolígrafo traza los bordes utilizando una **ruta de vecino más cercano**, dando una sensación orgánica de "dibujo a mano".
5. **Orden del relleno** — el interior se rellena usando un **algoritmo BFS (Flood Fill)**, creando una expansión en espiral natural desde el centro de cada región.
6. **Renderizado de fotogramas** — en cada frame, se superpone un sprite SVG del bolígrafo (rotado) sobre el búfer de píxeles con mezcla alpha.
7. **Codificación** — los frames se envían a `gif` (nativo) o `ffmpeg` (para MP4/WebM).

Todo el proceso se ejecuta en paralelo y nunca bloquea el hilo de la interfaz.

---

## 🚀 Instalación

### Binarios precompilados

> Próximamente — revisa la página de [Releases](https://github.com/CxstroDev/img2anim/releases).

### Compilar desde el código fuente

#### Requisitos

- [Rust](https://www.rust-lang.org/tools/install) (stable, toolchain `x86_64-pc-windows-msvc` en Windows)
- [Node.js 18+](https://nodejs.org/)
- [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (solo Windows)
- [FFmpeg](https://www.gyan.dev/ffmpeg/builds/) *(opcional — solo necesario para exportar MP4/WebM; el GIF funciona sin él)*

#### Pasos

```bash
# 1. Clona el repositorio
git clone https://github.com/CxstroDev/img2anim.git
cd img2anim

# 2. Instala las dependencias del frontend
npm install

# 3. Ejecuta en modo desarrollo
npm run tauri dev

# 4. Genera un ejecutable de producción
npm run tauri build
```

El instalador generado estará en src-tauri/target/release/bundle/.

Nota sobre el sprite del bolígrafo
El bolígrafo se renderiza desde un archivo SVG ubicado en src-tauri/pen.svg. Puedes reemplazarlo con cualquier SVG de tu elección — la app lo renderizará automáticamente en 36 ángulos diferentes para coincidir con la dirección del trazo.

Si el archivo no existe, la app usará un simple marcador circular naranja por defecto.

---

## 🎮 Uso

Selecciona una imagen — haz clic en "Seleccionar imagen…" y elige un archivo PNG, JPG, BMP o WebP.

Elige un formato — GIF (ligero, compatible universalmente), MP4 (mejor calidad) o WebM (mejor compresión).

Ajusta los parámetros (opcional — los valores por defecto funcionan para la mayoría de las imágenes):

Parámetro	Descripción
FPS	Fotogramas por segundo de la animación (5–60).
Duración	Segundos totales de la animación. Auméntalo para imágenes con mucho detalle.
Umbral	Punto de corte de brillo (0–255) entre "tinta" y "papel".
Invertir	Cambia tinta/papel — útil para dibujos claros sobre fondos oscuros.
Color original	Renderiza la animación con los colores reales de la imagen fuente.
Tamaño máx.	Dimensión máxima en píxeles — más pequeño = generación más rápida.
Pausa final	Segundos que se mantiene la imagen terminada antes de repetir.
Semilla	Semilla de ruido (reservada para futuros estilos de animación).
Genera — la barra de progreso muestra el estado del pipeline en tiempo real.

Previsualiza — la animación terminada se reproduce directamente dentro de la app.

Guardar como… — exporta a cualquier ubicación de tu disco.

---

## 🧱 Stack Tecnológico

Capa	Tecnología
Framework de escritorio	Tauri 2
Backend	Rust (image, gif, rayon, resvg, tiny-skia)
Frontend	TypeScript + Vite (Vanilla)
Codificación de video	ffmpeg (externo, opcional)
🗺️ Hoja de ruta
☑ Animación básica de boceto + relleno
☑ Exportación a múltiples formatos (GIF / MP4 / WebM)
☑ Modo a color
☑ Sprite de bolígrafo personalizado (SVG)
☑ Recordar últimas carpetas usadas
□ Presets: "Rápido / Balanceado / Alta calidad"
□ Auto-descarga de FFmpeg en el primer uso
□ Procesamiento por lotes
□ Tamaño de bolígrafo y color del rastro personalizables
□ Localización (Español / Inglés)

---

## 🤝 Contribuciones

Las solicitudes de extracción (Pull Requests), reportes de errores y sugerencias de nuevas funcionalidades son bienvenidas.

Haz un fork del repositorio.

Crea una rama para tu función: git checkout -b feat/mi-funcion.

Haz commit de tus cambios: git commit -m "feat: añade mi función".

Sube los cambios: git push origin feat/mi-funcion.

Abre un Pull Request.

Por favor, sigue la convención Conventional Commits para los mensajes de commit.

---

## 📄 Licencia

Licenciado bajo Apache License 2.0 — consulta el archivo LICENSE para más detalles.

Eres libre de usar, modificar y distribuir este software, incluso con fines comerciales, siempre que conserves el aviso de derechos de autor y el texto de la licencia.

---

## 🙏 Agradecimientos

La inspiración original proviene de daslearning-org/image-to-animation-offline.

El SVG del bolígrafo fue creado a medida para este proyecto.

Construido con los increíbles ecosistemas de Tauri, Rust e image-rs.

---

## <p align="center"> Hecho con 🦀 y un bolígrafo muy paciente. </p>