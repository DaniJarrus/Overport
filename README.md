# 🔌 Overport

> La forma más rápida, elegante y letal de liberar puertos en tu equipo sin pelearte con la terminal.

¿Te suena esta historia? Vas a levantar tu entorno local, ejecutas `npm run dev` o tu contenedor de Docker, y de repente la terminal te escupe el clásico y odiado error:
💥 **`EADDRINUSE: port 3000 is already in use`**

Tu cerebro suspira. Abres otra terminal. Buscas el comando `lsof` (o `netstat` en Windows) en Google porque nunca te acuerdas de los *flags* exactos. Encuentras el PID. Escribes `kill -9 12345` o `taskkill /F /PID`. Pierdes 3 minutos de tu vida.

**Overport** nace para que esto no vuelva a pasar. Nunca.

---

## ✨ Características Principales

* **👀 Visión de Rayos X:** Lista todos los puertos TCP en modo `LISTEN` de tu máquina. Sí, incluso los que el sistema intenta ocultarte (hola, `postgres`).
* **⭐ Sistema de Favoritos:** ¿Siempre usas el 8080, 3000 o 5432? Máchalos con una estrella y aparecerán siempre arriba. (Se guardan automáticamente).
* **🔍 Buscador en Tiempo Real:** Escribe el puerto o el nombre del proceso (ej. `node`) y filtra al instante.
* **🔪 El Botón "Killer":** Un clic para enviar una orden de cierre despiadada (`SIGKILL` en Mac, `taskkill` en Windows) al proceso que te está fastidiando el día.
* **🪶 Ridículamente Ligero:** Cero Electron. Construido con Rust y Tauri. Consume la misma RAM que una pestaña del bloc de notas.

---

## 🛠️ Stack Tecnológico

Optimizado para exprimir al máximo los procesadores modernos tanto en entornos Apple como Windows:

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2E2E2E?style=for-the-badge&logo=tauri&logoColor=FFC131)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=for-the-badge&logo=html5&logoColor=white)
![CSS3](https://img.shields.io/badge/CSS3-1572B6?style=for-the-badge&logo=css3&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows11&logoColor=white)

---

## 🚀 Instalación y Uso (Para Compañeros de Oficina)

Como esto es una app nativa, no necesitas instalar Node, Rust ni hacer cosas raras en la terminal.

### 🍎 Para macOS
1. Descarga el archivo **`Overport.app`**.
2. Arrástralo a tu carpeta de **Aplicaciones** (`/Applications`).
3. Ábrelo (quizás tengas que hacer *Clic derecho -> Abrir* la primera vez por las políticas de Apple para apps no firmadas por la App Store).

### 🪟 Para Windows
1. Descarga el ejecutable portable **`Overport-portable.exe`** (recomendado) o el archivo de instalación.
2. Ejecútalo o instálalo como cualquier otro programa.
3. Al abrirlo, Windows te pedirá permisos de Administrador (UAC). Acéptalos.

---

## 🔐 ¿Por qué me pide permisos de Administrador o la huella (Touch ID)?

No te asustes, no te estoy hackeando. Tanto macOS como Windows tienen una seguridad estricta y ocultan los procesos del sistema o de otros usuarios (como bases de datos locales). Para que Overport pueda ver *todos* los puertos (usando `lsof` en Mac o `netstat` en Windows) y, lo más importante, **tenga permiso para cerrarlos**, necesita elevar sus privilegios al arrancar:

* **En macOS:** Se auto-eleva a `root` de forma nativa pidiéndote la contraseña o Touch ID.
* **En Windows:** Declara en su *manifest* la necesidad de abrirse como Administrador (provocando el salto del UAC).

---

## ⚠️ Disclaimer (El aviso legal aburrido)

*Un gran poder conlleva una gran responsabilidad.* Overport cerrará de golpe lo que tú le digas. Si matas el proceso de tu base de datos local mientras está escribiendo datos, o cierras algo crítico del sistema operativo, será culpa tuya. **¡Mira bien a quién le das al botón de Liberar!**

---

*Desarrollado para que la oficina sea un lugar con menos frustraciones de red. ❤️*