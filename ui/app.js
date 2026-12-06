(() => {
  "use strict";

  const I18N = {
    en: {
      "status.checking": "Checking app.asar",
      "status.asarReady": "app.asar ready",
      "status.asarAutoHook": "app.asar (auto-hook)",
      "status.hookUnsupported": "Unsupported app.asar",
      "status.asarMissing": "app.asar not found",
      "status.ffmpegReady": "FFmpeg ready",
      "status.ffmpegInstall": "Install FFmpeg",
      "status.backups": (n) => (n === 1 ? "1 backup" : `${n} backups`),
      "advisory.asarMissingTitle": "Antigravity app.asar not found",
      "advisory.asarMissingBody": "Select Antigravity's resources/app.asar manually or install Antigravity in the default location.",
      "advisory.hookUnsupportedTitle": "Unsupported Antigravity app.asar structure",
      "advisory.hookUnsupportedBody": "Could not locate the window registration anchor in dist/utils.js. Live preview still works normally.",
      "action.locateAsar": "Locate app.asar",
      "section.source": "Wallpaper media",
      "section.appearance": "Appearance",
      "source.emptyTitle": "Choose or drop a file",
      "source.emptySub": "GIF, MP4, WebM, PNG, WE",
      "source.browse": "Browse",
      "source.weFolder": "Wallpaper Engine folder",
      "source.installedSub": "Currently active wallpaper",
      "dim.label": "Background dim",
      "mode.label": "Fit mode",
      "mode.stretch": "Stretch",
      "mode.contain": "Contain",
      "mode.center": "Center",
      "restart.auto": "Restart Antigravity after apply",
      "action.install": "Install wallpaper",
      "action.applySettings": "Settings only",
      "action.restart": "Restart app",
      "action.restore": "Restore original",
      "action.confirmRestore": "Confirm restore",
      "tooltip.refresh": "Refresh status",
      "tooltip.openFolder": "Open working directory",
      "preview.sampleTag": "Sample",
      "preview.installedTag": "Active",
      "preview.selectedTag": "Selected",
      "preview.sampleName": "Studio sample scene",
      "preview.sampleMeta": "960×580 · live",
      "preview.pause": "Pause",
      "preview.play": "Play",
      "preview.ideOverlay": "IDE overlay",
      "preview.transcoding": "Container codec not natively playable — generating FFmpeg preview...",
      "preview.fallbackFailed": (msg) => `Preview unavailable (${msg}). File can still be converted on install.`,
      "drop.release": "Drop media to preview",
      "phase.idle": "Ready",
      "phase.idleDetail": "Drop a GIF or video to preview",
      "phase.installing_deps": "Installing FFmpeg",
      "phase.preparing": "Preparing",
      "phase.converting": "Converting",
      "phase.patching": "Patching",
      "phase.restarting": "Restarting",
      "phase.done": "Done",
      "phase.error": "Error",
      "logs.title": "Logs",
      "logs.copy": "Copy",
      "logs.copied": "Copied",
      "logs.openFile": "Open file",
      "logs.clear": "Clear",
      "mock.conversations": "Conversations",
      "mock.thread1": "WebView2 live preview",
      "mock.thread2": "ASAR SHA-256 verify",
      "mock.thread3": "FFmpeg palette tuning",
      "mock.thread4": "GitHub release CI",
      "mock.prompt": "Verify dimming legibility over the active wallpaper before patching app.asar",
      "mock.reply": "Applying transparent shell rules across sidebar, conversation view, and composer surface.",
      "mock.composer": "Ask anything or refine layout...",
      "demo.ready": "Drop a local GIF, MP4, or WebM to preview dimming and fit modes.",
      "demo.simulatedInstall": "Browser preview mode: run the compiled Windows app to patch app.asar.",
      "demo.simulatedSettings": "Browser preview mode: settings updated in preview only.",
    },
    ru: {
      "status.checking": "Проверка app.asar",
      "status.asarReady": "app.asar готов",
      "status.asarAutoHook": "app.asar (авто-хук)",
      "status.hookUnsupported": "Несовместимый app.asar",
      "status.asarMissing": "app.asar не найден",
      "status.ffmpegReady": "FFmpeg найден",
      "status.ffmpegInstall": "Установить FFmpeg",
      "status.backups": (n) => {
        const mod10 = n % 10;
        const mod100 = n % 100;
        if (mod10 === 1 && mod100 !== 11) return `${n} бэкап`;
        if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return `${n} бэкапа`;
        return `${n} бэкапов`;
      },
      "advisory.asarMissingTitle": "Файл app.asar не найден",
      "advisory.asarMissingBody": "Укажите путь к resources/app.asar вручную или установите Antigravity в стандартную папку.",
      "advisory.hookUnsupportedTitle": "Неизвестная структура app.asar",
      "advisory.hookUnsupportedBody": "Точка подключения в dist/utils.js не найдена. Предпросмотр продолжает работать.",
      "action.locateAsar": "Указать app.asar",
      "section.source": "Файл обоев",
      "section.appearance": "Отображение",
      "source.emptyTitle": "Выберите или перетащите",
      "source.emptySub": "GIF, MP4, WebM, PNG, WE",
      "source.browse": "Обзор",
      "source.weFolder": "Папка Wallpaper Engine",
      "source.installedSub": "Текущие активные обои",
      "dim.label": "Затемнение фона",
      "mode.label": "Масштабирование",
      "mode.stretch": "Растянуть",
      "mode.contain": "Вписать",
      "mode.center": "Центр",
      "restart.auto": "Перезапускать Antigravity автоматически",
      "action.install": "Установить обои",
      "action.applySettings": "Только настройки",
      "action.restart": "Перезапустить",
      "action.restore": "Вернуть оригинал",
      "action.confirmRestore": "Подтвердить сброс",
      "tooltip.refresh": "Обновить статус",
      "tooltip.openFolder": "Открыть рабочую папку",
      "preview.sampleTag": "Образец",
      "preview.installedTag": "Активно",
      "preview.selectedTag": "Выбрано",
      "preview.sampleName": "Тестовая сцена",
      "preview.sampleMeta": "960×580 · живой",
      "preview.pause": "Пауза",
      "preview.play": "Играть",
      "preview.ideOverlay": "Макет IDE",
      "preview.transcoding": "Кодек не поддерживается WebView напрямую — создаю предпросмотр через FFmpeg...",
      "preview.fallbackFailed": (msg) => `Предпросмотр недоступен (${msg}). Конвертация при установке всё равно сработает.`,
      "drop.release": "Отпустите файл для предпросмотра",
      "phase.idle": "Готово",
      "phase.idleDetail": "Перетащите GIF или видео для предпросмотра",
      "phase.installing_deps": "Установка FFmpeg",
      "phase.preparing": "Подготовка",
      "phase.converting": "Конвертация",
      "phase.patching": "Патч ASAR",
      "phase.restarting": "Перезапуск",
      "phase.done": "Выполнено",
      "phase.error": "Ошибка",
      "logs.title": "Логи",
      "logs.copy": "Копировать",
      "logs.copied": "Скопировано",
      "logs.openFile": "Открыть файл",
      "logs.clear": "Очистить",
      "mock.conversations": "Диалоги",
      "mock.thread1": "Предпросмотр WebView2",
      "mock.thread2": "Проверка SHA-256 ASAR",
      "mock.thread3": "Палитра FFmpeg GIF",
      "mock.thread4": "Релиз GitHub Actions",
      "mock.prompt": "Проверьте читаемость текста на фоне выбранных обоев перед патчингом app.asar",
      "mock.reply": "Прозрачность применяется к сайдбару, области чата и нижней панели ввода.",
      "mock.composer": "Введите сообщение или команду...",
      "demo.ready": "Перетащите GIF, MP4 или WebM для проверки затемнения и режимов.",
      "demo.simulatedInstall": "Режим браузерного превью: для реального патчинга app.asar запустите Windows-приложение.",
      "demo.simulatedSettings": "Режим браузерного превью: настройки применены только в предпросмотре.",
    },
  };

  const isNative = Boolean(window.ipc && typeof window.ipc.postMessage === "function");

  const state = {
    lang: localStorage.getItem("agy_wp_lang") === "ru" ? "ru" : "en",
    dim: 0.6,
    mode: "stretch",
    restart: true,
    overlayVisible: true,
    playing: true,
    busy: false,
    phase: "idle",
    phaseDetail: "",
    selectedMedia: null,
    status: null,
    logs: [],
    restoreConfirmTimer: null,
    browserObjectUrl: null,
    fallbackRequestedFor: null,
  };

  const els = {
    versionTag: document.getElementById("version-tag"),
    demoBadge: document.getElementById("demo-badge"),
    asarDot: document.getElementById("asar-dot"),
    asarLabel: document.getElementById("asar-label"),
    asarIndicator: document.getElementById("asar-indicator"),
    ffmpegIndicator: document.getElementById("ffmpeg-indicator"),
    ffmpegDot: document.getElementById("ffmpeg-dot"),
    ffmpegLabel: document.getElementById("ffmpeg-label"),
    backupCountTop: document.getElementById("backup-count-top"),
    asarAdvisory: document.getElementById("asar-advisory"),
    advisoryTitle: document.getElementById("advisory-title"),
    advisoryBody: document.getElementById("advisory-body"),
    btnLocateAsar: document.getElementById("btn-locate-asar"),

    stageFrame: document.getElementById("stage-frame"),
    previewViewport: document.getElementById("preview-viewport"),
    previewCanvas: document.getElementById("preview-canvas"),
    previewImg: document.getElementById("preview-img"),
    previewVideo: document.getElementById("preview-video"),
    dimScrim: document.getElementById("dim-scrim"),
    ideMockup: document.getElementById("ide-mockup"),
    previewNotice: document.getElementById("preview-notice"),
    previewNoticeText: document.getElementById("preview-notice-text"),
    dropOverlay: document.getElementById("drop-overlay"),

    mediaSourceTag: document.getElementById("media-source-tag"),
    mediaName: document.getElementById("media-name"),
    mediaDetails: document.getElementById("media-details"),
    btnPlayToggle: document.getElementById("btn-play-toggle"),
    iconPause: document.getElementById("icon-pause"),
    iconPlay: document.getElementById("icon-play"),
    playToggleLabel: document.getElementById("play-toggle-label"),
    btnOverlayToggle: document.getElementById("btn-overlay-toggle"),
    fitReadout: document.getElementById("fit-readout"),

    dropzone: document.getElementById("dropzone"),
    dropzoneTitle: document.getElementById("dropzone-title"),
    dropzoneSub: document.getElementById("dropzone-sub"),
    btnBrowse: document.getElementById("btn-browse"),
    btnWeFolder: document.getElementById("btn-we-folder"),
    browserFileInput: document.getElementById("browser-file-input"),

    dimSlider: document.getElementById("dim-slider"),
    dimPercent: document.getElementById("dim-percent"),
    dimAlpha: document.getElementById("dim-alpha"),
    presetBtns: Array.from(document.querySelectorAll(".preset-btn")),
    segBtns: Array.from(document.querySelectorAll(".seg-btn")),
    restartToggle: document.getElementById("restart-toggle"),

    btnInstall: document.getElementById("btn-install"),
    btnApplySettings: document.getElementById("btn-apply-settings"),
    btnRestart: document.getElementById("btn-restart"),
    btnRestore: document.getElementById("btn-restore"),
    restoreLabel: document.getElementById("restore-label"),
    btnRefresh: document.getElementById("btn-refresh"),
    btnOpenFolder: document.getElementById("btn-open-folder"),

    phaseDot: document.getElementById("phase-dot"),
    phaseLabel: document.getElementById("phase-label"),
    pipelineDetail: document.getElementById("pipeline-detail"),
    progressRail: document.getElementById("progress-rail"),
    btnLogsToggle: document.getElementById("btn-logs-toggle"),
    logCount: document.getElementById("log-count"),
    logDrawer: document.getElementById("log-drawer"),
    logDrawerPath: document.getElementById("log-drawer-path"),
    logList: document.getElementById("log-list"),
    btnCopyLogs: document.getElementById("btn-copy-logs"),
    btnOpenLog: document.getElementById("btn-open-log"),
    btnClearLogs: document.getElementById("btn-clear-logs"),
  };

  function t(key, ...args) {
    const dict = I18N[state.lang] || I18N.en;
    const val = dict[key] ?? I18N.en[key] ?? key;
    return typeof val === "function" ? val(...args) : val;
  }

  function sendIpc(payload) {
    if (!isNative) return false;
    window.ipc.postMessage(JSON.stringify(payload));
    return true;
  }

  function formatBytes(bytes) {
    if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
    const units = ["B", "KB", "MB", "GB"];
    let idx = 0;
    let value = bytes;
    while (value >= 1024 && idx < units.length - 1) {
      value /= 1024;
      idx += 1;
    }
    return `${value.toFixed(idx === 0 ? 0 : 1)} ${units[idx]}`;
  }

  function formatTime(tsMs) {
    const d = new Date(tsMs || Date.now());
    const pad = (n) => String(n).padStart(2, "0");
    return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
  }

  /* ===========================================================
     Built-in Studio Sample Canvas (animated light-table scene)
     =========================================================== */
  const canvasCtx = els.previewCanvas.getContext("2d");
  let sampleTime = 0;
  let lastFrameTs = 0;

  function drawSampleScene(now) {
    requestAnimationFrame(drawSampleScene);
    if (!els.previewCanvas.classList.contains("is-visible")) return;
    if (!lastFrameTs) lastFrameTs = now;
    const dt = Math.min(0.05, (now - lastFrameTs) / 1000);
    lastFrameTs = now;
    if (state.playing) {
      sampleTime += dt * 0.45;
    }

    const w = els.previewCanvas.width;
    const h = els.previewCanvas.height;

    // Deep slate night backdrop
    const bg = canvasCtx.createLinearGradient(0, 0, w, h);
    bg.addColorStop(0, "#101622");
    bg.addColorStop(0.52, "#192334");
    bg.addColorStop(1, "#2a1d1c");
    canvasCtx.fillStyle = bg;
    canvasCtx.fillRect(0, 0, w, h);

    // Subtle architectural light ribbons (calm, studio-grade motion)
    const ribbons = [
      { yBase: 0.30, amp: 34, freq: 0.0042, phase: 0.0, color: "rgba(91, 156, 246, 0.30)", width: 150 },
      { yBase: 0.56, amp: 42, freq: 0.0033, phase: 1.9, color: "rgba(232, 162, 92, 0.24)", width: 130 },
      { yBase: 0.74, amp: 28, freq: 0.0051, phase: 3.4, color: "rgba(92, 198, 168, 0.22)", width: 110 },
    ];

    for (const r of ribbons) {
      canvasCtx.save();
      canvasCtx.beginPath();
      for (let x = 0; x <= w; x += 24) {
        const y =
          h * r.yBase +
          Math.sin(x * r.freq + sampleTime + r.phase) * r.amp +
          Math.cos(x * r.freq * 0.6 - sampleTime * 0.7) * (r.amp * 0.45);
        if (x === 0) canvasCtx.moveTo(x, y);
        else canvasCtx.lineTo(x, y);
      }
      canvasCtx.lineTo(w, h);
      canvasCtx.lineTo(0, h);
      canvasCtx.closePath();

      const grad = canvasCtx.createLinearGradient(0, h * r.yBase - r.width, 0, h * r.yBase + r.width);
      grad.addColorStop(0, "rgba(0,0,0,0)");
      grad.addColorStop(0.45, r.color);
      grad.addColorStop(1, "rgba(0,0,0,0)");
      canvasCtx.fillStyle = grad;
      canvasCtx.fill();
      canvasCtx.restore();
    }

    // Crisp horizon grid ticks for scale-mode clarity (Stretch vs Contain vs Center)
    canvasCtx.strokeStyle = "rgba(237, 237, 237, 0.06)";
    canvasCtx.lineWidth = 1;
    for (let x = 80; x < w; x += 80) {
      canvasCtx.beginPath();
      canvasCtx.moveTo(x + 0.5, 0);
      canvasCtx.lineTo(x + 0.5, h);
      canvasCtx.stroke();
    }
    for (let y = 72; y < h; y += 72) {
      canvasCtx.beginPath();
      canvasCtx.moveTo(0, y + 0.5);
      canvasCtx.lineTo(w, y + 0.5);
      canvasCtx.stroke();
    }
  }

  /* ===========================================================
     Rendering & State Synchronization
     =========================================================== */
  function applyI18n() {
    document.documentElement.lang = state.lang;
    for (const el of document.querySelectorAll("[data-i18n]")) {
      const key = el.getAttribute("data-i18n");
      const val = t(key);
      if (typeof val === "string") {
        el.textContent = val;
      }
    }
    for (const el of document.querySelectorAll("[data-i18n-title]")) {
      const key = el.getAttribute("data-i18n-title");
      const val = t(key);
      if (typeof val === "string") {
        el.setAttribute("title", val);
      }
    }
    for (const btn of document.querySelectorAll(".lang-btn")) {
      btn.classList.toggle("is-active", btn.dataset.lang === state.lang);
    }
    renderStatus();
    renderMediaSummary();
    renderPlayState();
    renderPhase();
    renderRestoreButton();
  }

  function applyAppearance() {
    const pct = Math.round(state.dim * 100);
    els.dimSlider.value = String(pct);
    els.dimSlider.style.setProperty("--fill", `${(pct / 92) * 100}%`);
    els.dimPercent.textContent = `${pct}%`;
    els.dimAlpha.textContent = state.dim.toFixed(2);
    els.dimScrim.style.backgroundColor = `rgba(19, 19, 19, ${state.dim.toFixed(3)})`;

    for (const btn of els.presetBtns) {
      btn.classList.toggle("is-active", Number(btn.dataset.dim) === pct);
    }

    els.previewViewport.setAttribute("data-mode", state.mode);
    for (const btn of els.segBtns) {
      const active = btn.dataset.mode === state.mode;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-checked", String(active));
    }

    els.fitReadout.textContent =
      state.mode === "stretch" ? "100% 100%" : state.mode === "contain" ? "contain" : "auto";
  }

  function renderPlayState() {
    els.iconPause.hidden = !state.playing;
    els.iconPlay.hidden = state.playing;
    els.playToggleLabel.textContent = state.playing ? t("preview.pause") : t("preview.play");

    const showingVideo = els.previewVideo.classList.contains("is-visible");
    if (showingVideo) {
      if (state.playing) {
        els.previewVideo.play().catch(() => {});
      } else {
        els.previewVideo.pause();
      }
    }
  }

  function showPreviewNotice(text) {
    if (!text) {
      els.previewNotice.hidden = true;
      return;
    }
    els.previewNoticeText.textContent = text;
    els.previewNotice.hidden = false;
  }

  function showMediaLayer(kind, url) {
    showPreviewNotice("");
    els.previewCanvas.classList.remove("is-visible");
    els.previewImg.classList.remove("is-visible");
    els.previewVideo.classList.remove("is-visible");

    if (kind === "canvas") {
      els.previewVideo.pause();
      els.previewVideo.removeAttribute("src");
      els.previewVideo.load();
      els.previewImg.removeAttribute("src");
      els.previewCanvas.classList.add("is-visible");
      els.btnPlayToggle.disabled = false;
      return;
    }

    if (kind === "gif" || kind === "image") {
      els.previewVideo.pause();
      els.previewVideo.removeAttribute("src");
      els.previewVideo.load();
      els.previewImg.src = url;
      els.previewImg.classList.add("is-visible");
      els.btnPlayToggle.disabled = true;
      return;
    }

    // Video
    els.previewImg.removeAttribute("src");
    els.previewVideo.src = url;
    els.previewVideo.classList.add("is-visible");
    els.btnPlayToggle.disabled = false;
    state.playing = true;
    renderPlayState();
    els.previewVideo.play().catch(() => {});
  }

  function selectMedia(media) {
    state.selectedMedia = media;
    state.fallbackRequestedFor = null;

    if (!media) {
      showMediaLayer("canvas");
      renderMediaSummary();
      updateActionDisabled();
      return;
    }

    showMediaLayer(
      media.kind === "gif" || media.kind === "image" ? media.kind : "video",
      media.media_url
    );
    renderMediaSummary();
    updateActionDisabled();
  }

  function renderMediaSummary(dimsText) {
    const m = state.selectedMedia;
    if (!m) {
      els.mediaSourceTag.textContent = t("preview.sampleTag");
      els.mediaName.textContent = t("preview.sampleName");
      els.mediaDetails.textContent = t("preview.sampleMeta");
      els.dropzoneTitle.textContent = t("source.emptyTitle");
      els.dropzoneSub.textContent = t("source.emptySub");
      return;
    }

    els.mediaSourceTag.textContent = m.is_installed
      ? t("preview.installedTag")
      : t("preview.selectedTag");
    els.mediaName.textContent = m.name;
    const parts = [m.ext.toUpperCase(), formatBytes(m.size_bytes)];
    if (dimsText) parts.push(dimsText);
    els.mediaDetails.textContent = parts.join(" · ");

    els.dropzoneTitle.textContent = m.name;
    els.dropzoneSub.textContent = m.source_note
      ? `${m.source_note} · ${formatBytes(m.size_bytes)}`
      : m.is_installed
        ? `${t("source.installedSub")} · ${formatBytes(m.size_bytes)}`
        : `${m.ext.toUpperCase()} · ${formatBytes(m.size_bytes)}`;
  }

  function renderStatus() {
    const s = state.status;
    if (!s) return;

    if (s.app_version) {
      els.versionTag.textContent = `v${s.app_version}`;
    }
    if (s.log_path) {
      els.logDrawerPath.textContent = s.log_path;
    }

    // ASAR indicator
    els.asarDot.className = "status-dot";
    els.asarIndicator.title = s.asar_path || "";
    if (!s.asar_exists) {
      els.asarDot.classList.add("is-error");
      els.asarLabel.textContent = t("status.asarMissing");
      els.asarAdvisory.hidden = false;
      els.advisoryTitle.textContent = t("advisory.asarMissingTitle");
      els.advisoryBody.textContent = t("advisory.asarMissingBody");
    } else if (s.hook_installed) {
      els.asarDot.classList.add("is-ok");
      els.asarLabel.textContent = t("status.asarReady");
      els.asarAdvisory.hidden = true;
    } else if (s.can_auto_hook) {
      els.asarDot.classList.add("is-ok");
      els.asarLabel.textContent = t("status.asarAutoHook");
      els.asarAdvisory.hidden = true;
    } else {
      els.asarDot.classList.add("is-warn");
      els.asarLabel.textContent = t("status.hookUnsupported");
      els.asarAdvisory.hidden = false;
      els.advisoryTitle.textContent = t("advisory.hookUnsupportedTitle");
      els.advisoryBody.textContent = t("advisory.hookUnsupportedBody");
    }

    // FFmpeg indicator (clickable 1-click auto-installer when missing)
    els.ffmpegDot.className = "status-dot";
    if (s.ffmpeg_path) {
      els.ffmpegDot.classList.add("is-ok");
      els.ffmpegLabel.textContent = t("status.ffmpegReady");
      els.ffmpegIndicator.classList.remove("is-actionable");
      els.ffmpegIndicator.title = s.ffmpeg_path;
    } else {
      els.ffmpegDot.classList.add("is-warn");
      els.ffmpegLabel.textContent = t("status.ffmpegInstall");
      els.ffmpegIndicator.classList.add("is-actionable");
      els.ffmpegIndicator.title = s.ffmpeg_install_hint || "Install FFmpeg automatically";
    }

    // Backups
    els.backupCountTop.textContent = t("status.backups", s.backup_count || 0);
    updateActionDisabled();
  }

  function updateActionDisabled() {
    const busy = state.busy;
    const hasFile = Boolean(state.selectedMedia && state.selectedMedia.path);
    const hasBackups = Boolean(state.status && state.status.backup_count > 0);

    els.btnInstall.disabled = busy || !hasFile;
    els.btnApplySettings.disabled = busy;
    els.btnRestart.disabled = busy;
    els.btnRestore.disabled = busy || !hasBackups;
    els.btnBrowse.disabled = busy;
    if (els.btnWeFolder) els.btnWeFolder.disabled = busy;
  }

  function renderPhase() {
    els.phaseDot.className = "phase-dot";
    if (["installing_deps", "preparing", "converting", "patching", "restarting"].includes(state.phase)) {
      els.phaseDot.classList.add("is-active");
    } else if (state.phase === "done") {
      els.phaseDot.classList.add("is-done");
    } else if (state.phase === "error") {
      els.phaseDot.classList.add("is-error");
    }

    els.phaseLabel.textContent = t(`phase.${state.phase}`);
    els.pipelineDetail.textContent = state.phaseDetail || t("phase.idleDetail");
    els.progressRail.hidden = !state.busy;
  }

  function renderRestoreButton() {
    const confirming = Boolean(state.restoreConfirmTimer);
    els.btnRestore.classList.toggle("is-confirming", confirming);
    els.restoreLabel.textContent = confirming ? t("action.confirmRestore") : t("action.restore");
  }

  function appendLog(entry) {
    state.logs.push(entry);
    if (state.logs.length > 300) {
      state.logs.shift();
    }
    els.logCount.textContent = String(state.logs.length);

    const row = document.createElement("div");
    row.className = `log-row is-${entry.level || "info"}`;

    const time = document.createElement("span");
    time.className = "log-time";
    time.textContent = formatTime(entry.timestamp_ms);

    const msg = document.createElement("span");
    msg.className = "log-msg";
    msg.textContent = entry.message;

    row.append(time, msg);
    els.logList.appendChild(row);
    els.logList.scrollTop = els.logList.scrollHeight;

    state.phaseDetail = entry.message;
    renderPhase();

    if (entry.level === "error" && els.logDrawer.hidden) {
      setLogsExpanded(true);
    }
  }

  function setLogsExpanded(expanded) {
    els.logDrawer.hidden = !expanded;
    els.btnLogsToggle.setAttribute("aria-expanded", String(expanded));
  }

  /* ===========================================================
     Media Element Load & Fallback Handling
     =========================================================== */
  els.previewVideo.addEventListener("loadedmetadata", () => {
    const vw = els.previewVideo.videoWidth;
    const vh = els.previewVideo.videoHeight;
    if (vw && vh) {
      renderMediaSummary(`${vw}×${vh}`);
    }
  });

  els.previewImg.addEventListener("load", () => {
    const nw = els.previewImg.naturalWidth;
    const nh = els.previewImg.naturalHeight;
    if (nw && nh) {
      renderMediaSummary(`${nw}×${nh}`);
    }
  });

  els.previewVideo.addEventListener("error", () => {
    const media = state.selectedMedia;
    if (!media || media.kind !== "video") return;
    if (isNative && state.fallbackRequestedFor !== media.path) {
      state.fallbackRequestedFor = media.path;
      showPreviewNotice(t("preview.transcoding"));
      sendIpc({ cmd: "preview_fallback", file: media.path });
    } else if (!isNative) {
      showPreviewNotice(t("preview.fallbackFailed", "unsupported browser codec"));
    }
  });

  /* ===========================================================
     Native IPC Receiver
     =========================================================== */
  window.__AGY_RECEIVE__ = function (event) {
    if (!event || !event.type) return;
    const payload = event.payload;

    switch (event.type) {
      case "init": {
        if (payload.status) {
          state.status = payload.status;
          if (payload.status.config) {
            state.dim = Number.isFinite(payload.status.config.dim) ? payload.status.config.dim : 0.6;
            state.mode = payload.status.config.mode || "stretch";
          }
          applyAppearance();
          renderStatus();
        }
        if (payload.current_media) {
          selectMedia(payload.current_media);
        }
        break;
      }
      case "status": {
        state.status = payload;
        renderStatus();
        break;
      }
      case "file_selected": {
        selectMedia(payload);
        appendLog({
          timestamp_ms: Date.now(),
          level: "info",
          message: `Selected ${payload.name} (${formatBytes(payload.size_bytes)})`,
        });
        break;
      }
      case "installed_media_updated": {
        if (payload && (!state.selectedMedia || state.selectedMedia.is_installed)) {
          selectMedia(payload);
        }
        break;
      }
      case "file_rejected": {
        appendLog({
          timestamp_ms: Date.now(),
          level: "warn",
          message: payload?.message || "Unsupported file format",
        });
        break;
      }
      case "drag_state": {
        const active = Boolean(payload?.active);
        els.dropOverlay.hidden = !active;
        els.stageFrame.classList.toggle("is-dragover", active);
        els.dropzone.classList.toggle("is-dragover", active);
        break;
      }
      case "log": {
        appendLog(payload);
        break;
      }
      case "phase": {
        state.phase = payload?.phase || "idle";
        state.phaseDetail = payload?.detail || "";
        renderPhase();
        break;
      }
      case "busy": {
        state.busy = Boolean(payload);
        updateActionDisabled();
        renderPhase();
        break;
      }
      case "preview_fallback_ready": {
        if (payload?.media_url) {
          showMediaLayer("gif", payload.media_url);
        }
        break;
      }
      case "preview_fallback_error": {
        showPreviewNotice(t("preview.fallbackFailed", payload?.message || "error"));
        break;
      }
    }
  };

  /* ===========================================================
     Browser Standalone Mode Helpers
     =========================================================== */
  function loadBrowserFile(file) {
    if (!file) return;
    const ext = (file.name.split(".").pop() || "").toLowerCase();
    const supported = ["gif", "mp4", "webm", "mkv", "mov", "avi", "png", "jpg", "jpeg", "webp", "bmp"];
    if (!supported.includes(ext)) {
      appendLog({
        timestamp_ms: Date.now(),
        level: "warn",
        message: `Unsupported format: .${ext}`,
      });
      return;
    }
    if (state.browserObjectUrl) {
      URL.revokeObjectURL(state.browserObjectUrl);
    }
    state.browserObjectUrl = URL.createObjectURL(file);
    const kind = ext === "gif" ? "gif" : ["png", "jpg", "jpeg", "webp", "bmp"].includes(ext) ? "image" : "video";
    selectMedia({
      path: file.name,
      name: file.name,
      ext,
      size_bytes: file.size,
      media_url: state.browserObjectUrl,
      kind,
      is_installed: false,
    });
    appendLog({
      timestamp_ms: Date.now(),
      level: "info",
      message: `Loaded local preview: ${file.name} (${formatBytes(file.size)})`,
    });
  }

  /* ===========================================================
     DOM Event Wiring
     =========================================================== */
  for (const btn of document.querySelectorAll(".lang-btn")) {
    btn.addEventListener("click", () => {
      state.lang = btn.dataset.lang;
      localStorage.setItem("agy_wp_lang", state.lang);
      applyI18n();
    });
  }

  els.dimSlider.addEventListener("input", () => {
    state.dim = Number(els.dimSlider.value) / 100;
    applyAppearance();
  });

  for (const btn of els.presetBtns) {
    btn.addEventListener("click", () => {
      state.dim = Number(btn.dataset.dim) / 100;
      applyAppearance();
    });
  }

  for (const btn of els.segBtns) {
    btn.addEventListener("click", () => {
      state.mode = btn.dataset.mode;
      applyAppearance();
    });
  }

  els.restartToggle.addEventListener("change", () => {
    state.restart = els.restartToggle.checked;
  });

  els.btnPlayToggle.addEventListener("click", () => {
    state.playing = !state.playing;
    renderPlayState();
  });

  els.btnOverlayToggle.addEventListener("click", () => {
    state.overlayVisible = !state.overlayVisible;
    els.ideMockup.classList.toggle("is-hidden", !state.overlayVisible);
    els.btnOverlayToggle.classList.toggle("is-active", state.overlayVisible);
    els.btnOverlayToggle.setAttribute("aria-pressed", String(state.overlayVisible));
  });

  function triggerPickFile() {
    if (state.busy) return;
    if (!sendIpc({ cmd: "pick_file" })) {
      els.browserFileInput.click();
    }
  }

  els.btnBrowse.addEventListener("click", (e) => {
    e.stopPropagation();
    triggerPickFile();
  });

  if (els.btnWeFolder) {
    els.btnWeFolder.addEventListener("click", () => {
      if (state.busy) return;
      if (!sendIpc({ cmd: "pick_wallpaper_engine" })) {
        appendLog({
          timestamp_ms: Date.now(),
          level: "info",
          message: t("demo.simulatedInstall"),
        });
      }
    });
  }

  els.dropzone.addEventListener("click", triggerPickFile);
  els.dropzone.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      triggerPickFile();
    }
  });

  els.browserFileInput.addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    loadBrowserFile(file);
    els.browserFileInput.value = "";
  });

  // HTML5 drag-and-drop fallback for standalone browser mode
  if (!isNative) {
    let dragDepth = 0;
    window.addEventListener("dragenter", (e) => {
      e.preventDefault();
      dragDepth += 1;
      els.dropOverlay.hidden = false;
      els.stageFrame.classList.add("is-dragover");
      els.dropzone.classList.add("is-dragover");
    });
    window.addEventListener("dragover", (e) => {
      e.preventDefault();
    });
    window.addEventListener("dragleave", () => {
      dragDepth = Math.max(0, dragDepth - 1);
      if (dragDepth === 0) {
        els.dropOverlay.hidden = true;
        els.stageFrame.classList.remove("is-dragover");
        els.dropzone.classList.remove("is-dragover");
      }
    });
    window.addEventListener("drop", (e) => {
      e.preventDefault();
      dragDepth = 0;
      els.dropOverlay.hidden = true;
      els.stageFrame.classList.remove("is-dragover");
      els.dropzone.classList.remove("is-dragover");
      const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      loadBrowserFile(file);
    });
  }

  els.btnInstall.addEventListener("click", () => {
    if (!state.selectedMedia) return;
    if (
      !sendIpc({
        cmd: "install",
        file: state.selectedMedia.path,
        dim: state.dim,
        mode: state.mode,
        restart: state.restart,
      })
    ) {
      appendLog({
        timestamp_ms: Date.now(),
        level: "info",
        message: t("demo.simulatedInstall"),
      });
    }
  });

  els.btnApplySettings.addEventListener("click", () => {
    if (
      !sendIpc({
        cmd: "apply_settings",
        dim: state.dim,
        mode: state.mode,
        restart: state.restart,
      })
    ) {
      appendLog({
        timestamp_ms: Date.now(),
        level: "success",
        message: t("demo.simulatedSettings"),
      });
    }
  });

  els.btnRestart.addEventListener("click", () => {
    if (!sendIpc({ cmd: "restart_antigravity" })) {
      appendLog({
        timestamp_ms: Date.now(),
        level: "info",
        message: t("demo.simulatedInstall"),
      });
    }
  });

  els.btnRestore.addEventListener("click", () => {
    if (!state.restoreConfirmTimer) {
      state.restoreConfirmTimer = window.setTimeout(() => {
        state.restoreConfirmTimer = null;
        renderRestoreButton();
      }, 4000);
      renderRestoreButton();
      return;
    }

    window.clearTimeout(state.restoreConfirmTimer);
    state.restoreConfirmTimer = null;
    renderRestoreButton();
    if (!sendIpc({ cmd: "restore_original" })) {
      appendLog({
        timestamp_ms: Date.now(),
        level: "info",
        message: t("demo.simulatedInstall"),
      });
    }
  });

  els.btnRefresh.addEventListener("click", () => {
    if (!sendIpc({ cmd: "refresh_status" })) {
      appendLog({
        timestamp_ms: Date.now(),
        level: "info",
        message: "Preview status refreshed.",
      });
    }
  });

  els.asarIndicator.addEventListener("click", () => {
    if (state.status && !state.status.asar_exists) {
      sendIpc({ cmd: "pick_asar" });
    } else {
      sendIpc({ cmd: "refresh_status" });
    }
  });

  els.btnLocateAsar.addEventListener("click", () => {
    sendIpc({ cmd: "pick_asar" });
  });

  els.ffmpegIndicator.addEventListener("click", () => {
    if (state.busy) return;
    if (state.status && !state.status.ffmpeg_path) {
      sendIpc({ cmd: "install_ffmpeg" });
    } else {
      sendIpc({ cmd: "refresh_status" });
    }
  });

  els.btnOpenFolder.addEventListener("click", () => {
    sendIpc({ cmd: "open_work_dir" });
  });

  els.btnLogsToggle.addEventListener("click", () => {
    setLogsExpanded(els.logDrawer.hidden);
  });

  els.btnCopyLogs.addEventListener("click", () => {
    const text = state.logs
      .map((l) => `[${formatTime(l.timestamp_ms)}] ${l.message}`)
      .join("\n");
    if (navigator.clipboard && text) {
      navigator.clipboard.writeText(text).then(() => {
        els.btnCopyLogs.textContent = t("logs.copied");
        setTimeout(() => {
          els.btnCopyLogs.textContent = t("logs.copy");
        }, 1200);
      });
    }
  });

  els.btnOpenLog.addEventListener("click", () => {
    sendIpc({ cmd: "open_log_file" });
  });

  els.btnClearLogs.addEventListener("click", () => {
    state.logs = [];
    els.logList.innerHTML = "";
    els.logCount.textContent = "0";
  });

  /* ===========================================================
     Startup
     =========================================================== */
  applyAppearance();
  applyI18n();
  requestAnimationFrame(drawSampleScene);

  if (isNative) {
    sendIpc({ cmd: "init" });
  } else {
    // Standalone browser preview mode
    const hideDemoBadge = new URLSearchParams(window.location.search).get("preview") === "app";
    els.demoBadge.hidden = hideDemoBadge;
    state.status = {
      app_version: "0.4.0",
      platform: "windows",
      asar_exists: true,
      hook_installed: true,
      can_auto_hook: true,
      missing_entries: [],
      ffmpeg_path: "ffmpeg",
      backup_count: 2,
      log_path: "%LOCALAPPDATA%\\antigravity-wallpaper\\wallpaper.log",
      config: { dim: 0.6, mode: "stretch" },
    };
    renderStatus();
    appendLog({
      timestamp_ms: Date.now(),
      level: "info",
      message: t("demo.ready"),
    });
  }
})();
