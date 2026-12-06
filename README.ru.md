# Antigravity Wallpaper

[English](README.md) | **Русский**

[![Платформы: Windows | Linux | macOS](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-1f242c)](#установка)
[![Написано на Rust](https://img.shields.io/badge/rust-2021-1f242c)](#сборка-из-исходников)
[![Лицензия: MIT](https://img.shields.io/badge/license-MIT-1f242c)](LICENSE)

Лёгкая кроссплатформенная утилита на Rust (**Windows, Linux (Ubuntu/Debian/Fedora/Arch) и macOS**) со встроенным **HTML-интерфейсом и живым предпросмотром IDE** для установки анимированных GIF и видео-обоев в Antigravity — с автоматической установкой хука и FFmpeg.

![Интерфейс Antigravity Wallpaper](docs/preview.png)

## Возможности

- **Полностью автоматическая установка** — сама вставляет `dist/bg.gif`, `dist/local-wallpaper.cjs` и подключает хук в `dist/utils.js` на чистом или обновлённом `app.asar`, а при выборе видео без FFmpeg автоматически устанавливает **FFmpeg** через пакетный менеджер ОС (`winget`/`choco`/`scoop` на Windows, `apt`/`dnf`/`pacman`/`zypper` через `pkexec` на Linux, `brew` на macOS).
- **Нативный WebView на всех ОС** — Edge WebView2 (Windows), WKWebView (macOS) и WebKitGTK с поддержкой X11/Wayland (Linux). HTML, CSS, JS и модуль инъекции вшиты в один бинарник.
- **Живой предпросмотр Antigravity** — воспроизводит выбранный GIF или видеоролик под масштабированным макетом интерфейса Antigravity с мгновенным подбором затемнения (`0–92%`), режимов (`Растянуть` / `Вписать` / `Центр`), паузой и скрытием макета IDE.
- **Глубокая прозрачность интерфейса** — обои видны в левой панели чата при split-режиме со встроенным браузером, в пузырях сообщений пользователя, на кнопке `+ New Conversation`, в блоках вывода команд / `<pre>` (без чёрной подложки и тёмного градиента сверху) и в переключателе `Preview | Raw`, при этом выпадающие меню, диалоги, тултипы и цветные кнопки сохраняют читаемость.
- **Drag-and-drop и потоковый предпросмотр** — перетаскивайте `.gif`, `.mp4`, `.webm`, `.mkv`, `.mov`, `.avi`, статичные картинки (`.png`, `.jpg`, `.webp`, `.bmp`) или **папки Wallpaper Engine Workshop** (`steamapps\workshop\content\431960\<id>`, `project.json`, `scene.pkg`) прямо в окно.
- **Поддержка Wallpaper Engine (без записи экрана)** — кнопка **Папка Wallpaper Engine** открывает каталог Workshop `431960` в один клик: `video`-обои берутся напрямую в оригинале, а из `scene.pkg` на чистом Rust напрямую извлекается полноразмерный арт (`RGBA8888`, `DXT1`, `DXT5`, LZ4 и встроенные PNG/JPG/WebP/MP4) — без записи экрана, без курсора и без шумов.
- **24-битный анимированный WebP для видео** — видеофайлы кодируются в полноценный 24-битный анимированный WebP (`20 fps`, до `1280 px`, без зерна и 128-цветного дизеринга GIF), с автоматическим фолбэком на GIF при отсутствии `libwebp`.
- **Безопасный патчинг и откат** — сверяет SHA-256 хеш каждой записи в пересобранном `app.asar`, автоматически создаёт копию оригинала `app.asar.original.<timestamp>.bak`, запрашивает права через `pkexec` (Linux) / `osascript` (macOS) при записи в системные каталоги, обновляет ad-hoc подпись `codesign` для `.app` на macOS и позволяет откатиться в один клик с подтверждением.
- **Двуязычный интерфейс и CLI** — мгновенное переключение `EN / RU` в шапке и консольные флаги (`--set`, `--install-deps`, `--restore`, `--status`, `--asar`).

## Установка

Скачайте готовую сборку со страницы [GitHub Releases](https://github.com/ASAPok/rust-antigravity-wallpaper/releases):

### Windows (10 / 11)
1. Скачайте и запустите `rust-antigravity-wallpaper-windows-x64.exe`.
2. Edge WebView2 уже встроен в Windows 10/11; если FFmpeg отсутствует, утилита сама установит его через `winget` при установке видео (или по кнопке **Установить FFmpeg** в шапке).

### Linux (Ubuntu / Debian / Mint / Pop!_OS)
Установите `.deb`-пакет — `apt` автоматически подтянет `libwebkit2gtk-4.1-0`, `libgtk-3-0` и `ffmpeg`:
```bash
sudo apt install ./rust-antigravity-wallpaper_*_amd64.deb
rust-antigravity-wallpaper
```
Для Fedora, Arch, openSUSE используйте портативный `rust-antigravity-wallpaper-linux-x64.tar.gz` либо скрипт `./scripts/install.sh` при сборке из исходников.

### macOS (Apple Silicon и Intel)
1. Скачайте `Antigravity-Wallpaper-macos-arm64.dmg` (Apple Silicon) или `Antigravity-Wallpaper-macos-x64.dmg` (Intel).
2. Перетащите **Antigravity Wallpaper.app** в `/Applications` и запустите.
3. Если Gatekeeper предупредит о неподписанной сборке сообщества при первом запуске:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Antigravity Wallpaper.app"
   ```

### Сборка из исходников

Требуется Rust `1.92+` ([rustup.rs](https://rustup.rs/)). На Linux и macOS можно запустить `./scripts/install.sh` — скрипт сам поставит зависимости WebKitGTK, FFmpeg, Rust и соберёт приложение.

```bash
# Зависимости сборки на Ubuntu / Debian
sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev pkg-config ffmpeg

git clone https://github.com/ASAPok/rust-antigravity-wallpaper.git
cd rust-antigravity-wallpaper
cargo build --release
```

## Использование

### Графический интерфейс
1. Запустите **Antigravity Wallpaper** — программа сама найдёт `app.asar` на Windows, Linux или macOS (при нестандартном расположении нажмите **Указать app.asar**).
2. Перетащите `.gif` или видео в окно (или нажмите **Обзор**).
3. Подберите **Затемнение фона** (`0–92%`) и **Масштабирование** (`Растянуть` / `Вписать` / `Центр`) в окне живого предпросмотра.
4. Нажмите **Установить обои** — утилита сама установит FFmpeg (если нужен), сконвертирует видео в GIF, установит/обновит хук в `app.asar` с проверкой SHA-256 и перезапустит Antigravity.
5. Для изменения только затемнения или режима нажмите **Только настройки**.
6. Для полного отката на оригинал дважды нажмите **Вернуть оригинал**.

> **Браузерный предпросмотр:** откройте `ui/index.html` в любом браузере, чтобы протестировать интерфейс и локальные GIF/MP4/WebM без сборки Rust.

### Командная строка (CLI)

```bash
# Проверить ОС, путь app.asar, готовность авто-хука, FFmpeg и бэкапы (JSON)
rust-antigravity-wallpaper --status

# Автоматически установить FFmpeg через пакетный менеджер системы
rust-antigravity-wallpaper --install-deps

# Установить обои из консоли (хук и FFmpeg установятся автоматически)
rust-antigravity-wallpaper --set "/path/to/loop.mp4" --dim 0.65 --mode stretch

# Установить обои прямо из папки Wallpaper Engine (video или scene)
rust-antigravity-wallpaper --set "D:\SteamLibrary\steamapps\workshop\content\431960\965748201" --dim 0.55

# Поддерживаются проценты (> 1.0) и свой путь к app.asar
rust-antigravity-wallpaper --set "/path/to/bg.gif" --dim 45 --mode contain --asar "/custom/resources/app.asar" --no-restart

# Восстановить исходный app.asar из бэкапа
rust-antigravity-wallpaper --restore
```

### Рабочие каталоги и переменные окружения

| Платформа | Рабочая папка (`config.json`, `wallpaper.gif`, `wallpaper.log`) |
| --- | --- |
| **Windows** | `%LOCALAPPDATA%\antigravity-wallpaper` |
| **Linux** | `$XDG_CONFIG_HOME/antigravity-wallpaper` (по умолчанию `~/.config/antigravity-wallpaper`) |
| **macOS** | `~/Library/Application Support/antigravity-wallpaper` |

| Переменная | Назначение |
| --- | --- |
| `AGY_ASAR_OVERRIDE` | Свой путь к `app.asar` |
| `AGY_EXE_OVERRIDE` | Свой путь к исполняемому файлу Antigravity |
| `AGY_NO_CLOSE` | Не закрывать и не перезапускать Antigravity (для безопасных тестов) |

## Структура проекта

```text
├── .github/workflows/             # Кроссплатформенный CI + релизы (.exe, .deb, .tar.gz, .dmg)
├── assets/
│   └── antigravity-wallpaper.cjs  # Кроссплатформенный модуль стилей и прозрачности для Electron
├── docs/
│   └── preview.png                # Скриншот интерфейса
├── scripts/
│   └── install.sh                 # Скрипт автоустановки зависимостей и сборки для Linux/macOS
├── src/
│   ├── main.rs                    # Точка входа и парсер CLI
│   ├── config.rs                  # Кроссплатформенные пути, config.json, репортер событий и логов
│   ├── asar.rs                    # Инспекция ASAR, автоустановка хука, SHA-256, elevation и бэкапы
│   ├── wallpaper.rs               # Автоустановка FFmpeg, конвертация, управление процессом ОС
│   ├── wallpaper_engine.rs        # Импорт Wallpaper Engine, захват scene-сцен и распаковщик PKG/TEX на Rust
│   └── ui.rs                      # Нативный WebView (WebView2 / WKWebView / WebKitGTK), Range-стриминг, IPC
└── ui/
    ├── index.html                 # HTML-разметка и макет предпросмотра Antigravity
    ├── styles.css                 # Графитовая дизайн-система
    └── app.js                     # Живой предпросмотр, локализация EN/RU, IPC и браузерный фолбэк
```

## Авторы

- **Автор:** [Dmitry Sokolov (@ASAPok)](https://github.com/ASAPok)
- **Соавтор / ИИ-помощник:** **Gemini** (Google)

## Дисклеймер

Неофициальный проект сообщества, не связанный с Google. Утилита изменяет локальный файл `app.asar`; перед патчингом автоматически сохраняется оригинальная копия для отката.

## Лицензия

Распространяется под лицензией [MIT](LICENSE).
