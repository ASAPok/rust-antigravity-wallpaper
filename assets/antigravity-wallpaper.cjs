"use strict";

const crypto = require("node:crypto");
const fs = require("node:fs");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");

function resolveWorkDir() {
    if (process.platform === "win32") {
        return path.join(
            process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local"),
            "antigravity-wallpaper"
        );
    }
    if (process.platform === "darwin") {
        return path.join(os.homedir(), "Library", "Application Support", "antigravity-wallpaper");
    }
    return path.join(
        process.env.XDG_CONFIG_HOME || path.join(os.homedir(), ".config"),
        "antigravity-wallpaper"
    );
}

const WORK_DIR = resolveWorkDir();
const LOG = path.join(WORK_DIR, "wallpaper.log");
const CONFIG = path.join(WORK_DIR, "config.json");

function log(message) {
    try {
        fs.mkdirSync(WORK_DIR, { recursive: true });
        fs.appendFileSync(LOG, `${new Date().toISOString()} ${message}\n`);
    } catch {}
}

let cachedMedia;
function getMedia() {
    if (cachedMedia === undefined) {
        const buf = fs.readFileSync(path.join(__dirname, "bg.gif"));
        let mime = "image/gif";
        let isVideo = false;
        if (buf.length >= 8 && buf[0] === 0x89 && buf[1] === 0x50 && buf[2] === 0x4e && buf[3] === 0x47) {
            mime = "image/png";
        } else if (buf.length >= 3 && buf[0] === 0xff && buf[1] === 0xd8 && buf[2] === 0xff) {
            mime = "image/jpeg";
        } else if (buf.length >= 12 && buf.toString("ascii", 0, 4) === "RIFF" && buf.toString("ascii", 8, 12) === "WEBP") {
            mime = "image/webp";
        } else if (buf.length >= 2 && buf[0] === 0x42 && buf[1] === 0x4d) {
            mime = "image/bmp";
        } else if (buf.length >= 12 && buf.toString("ascii", 4, 8) === "ftyp") {
            mime = "video/mp4";
            isVideo = true;
        } else if (buf.length >= 4 && buf[0] === 0x1a && buf[1] === 0x45 && buf[2] === 0xdf && buf[3] === 0xa3) {
            mime = "video/webm";
            isVideo = true;
        }
        cachedMedia = {
            buf,
            mime,
            isVideo,
            dataUrl: isVideo ? null : `data:${mime};base64,${buf.toString("base64")}`
        };
    }
    return cachedMedia;
}

let videoServerUrlPromise;
function ensureVideoServerUrl() {
    if (videoServerUrlPromise) return videoServerUrlPromise;
    videoServerUrlPromise = new Promise((resolve, reject) => {
        const media = getMedia();
        const token = "/" + crypto.randomBytes(16).toString("hex");
        const total = media.buf.length;
        const server = http.createServer((req, res) => {
            if (!req.url || req.url.split("?")[0] !== token) {
                res.writeHead(404);
                res.end();
                return;
            }
            const baseHeaders = {
                "Content-Type": media.mime,
                "Accept-Ranges": "bytes",
                "Cache-Control": "no-store",
                "Access-Control-Allow-Origin": "*"
            };
            const rangeHeader = req.headers.range;
            if (rangeHeader && rangeHeader.startsWith("bytes=")) {
                const first = rangeHeader.slice(6).split(",")[0].trim();
                const dash = first.indexOf("-");
                const startStr = dash >= 0 ? first.slice(0, dash) : "";
                const endStr = dash >= 0 ? first.slice(dash + 1) : "";
                let start;
                let end;
                if (startStr === "") {
                    const suffix = parseInt(endStr, 10);
                    if (!Number.isFinite(suffix) || suffix <= 0) {
                        res.writeHead(416, { "Content-Range": `bytes */${total}` });
                        res.end();
                        return;
                    }
                    start = Math.max(0, total - suffix);
                    end = total - 1;
                } else {
                    start = parseInt(startStr, 10);
                    end = endStr === "" ? total - 1 : Math.min(total - 1, parseInt(endStr, 10));
                }
                if (!Number.isFinite(start) || !Number.isFinite(end) || start < 0 || start >= total || end < start) {
                    res.writeHead(416, { "Content-Range": `bytes */${total}` });
                    res.end();
                    return;
                }
                res.writeHead(206, Object.assign({}, baseHeaders, {
                    "Content-Range": `bytes ${start}-${end}/${total}`,
                    "Content-Length": String(end - start + 1)
                }));
                if (req.method === "HEAD") {
                    res.end();
                } else {
                    res.end(media.buf.subarray(start, end + 1));
                }
                return;
            }
            res.writeHead(200, Object.assign({}, baseHeaders, {
                "Content-Length": String(total)
            }));
            if (req.method === "HEAD") {
                res.end();
            } else {
                res.end(media.buf);
            }
        });
        server.on("error", (err) => {
            videoServerUrlPromise = undefined;
            reject(err);
        });
        server.listen(0, "127.0.0.1", () => {
            server.unref();
            const addr = server.address();
            const url = `http://127.0.0.1:${addr.port}${token}`;
            log(`video wallpaper server listening on ${url} (${media.mime}, ${total} bytes)`);
            resolve(url);
        });
    });
    return videoServerUrlPromise;
}

function readConfig() {
    try {
        return JSON.parse(fs.readFileSync(CONFIG, "utf8")) || {};
    } catch {
        return {};
    }
}

const SHARED_RULES_CSS = `
    #root, .agy-shell, .agy-inset-shell, .agy-sheet, .browser-hole-ancestor,
    [data-browser-hole]:not([data-browser-hole="false"]):not([data-browser-hole=""]),
    .agy-home, [data-testid="conversation-view"],
    [data-main-content], [data-main-content-body], [data-main-content-header],
    [data-side-panel], [data-side-panel-body], [data-side-panel-header], [data-side-panel-strip],
    [data-tiling-root], [data-tiling-split], [data-tiling-pane], [data-pane-id],
    [data-panel], [data-panel-group],
    [data-testid="bottom-terminal-panel"],
    [data-testid="pane-titlebar-toolbar"],
    .bg-sidebar,
    [data-agy-wp-surface="1"] {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
    }
    iframe:not([data-browser-hole]) {
        background-color: transparent !important;
        background: transparent !important;
        color-scheme: dark !important;
    }
    .surface-composer, .surface-composer-card {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
        backdrop-filter: none !important;
        -webkit-backdrop-filter: none !important;
    }
    [class*="from-card"],
    [class*="via-card"],
    [class*="to-card"],
    [class*="from-background"],
    [class*="via-background"],
    [class*="to-background"],
    [class*="from-sidebar"],
    [class*="via-sidebar"],
    [class*="to-sidebar"],
    [class*="from-muted"],
    [class*="via-muted"],
    [class*="to-muted"],
    [class*="from-accent"],
    [class*="via-accent"],
    [class*="to-accent"],
    [class*="from-secondary"],
    [class*="via-secondary"],
    [class*="to-secondary"],
    [class*="from-popover"],
    [class*="via-popover"],
    [class*="to-popover"],
    [class*="from-surface"],
    [class*="via-surface"],
    [class*="to-surface"],
    [class*="from-black"],
    [class*="via-black"],
    [class*="to-black"],
    [class*="from-zinc-8"],
    [class*="via-zinc-8"],
    [class*="to-zinc-8"],
    [class*="from-zinc-9"],
    [class*="via-zinc-9"],
    [class*="to-zinc-9"],
    [class*="from-neutral-8"],
    [class*="via-neutral-8"],
    [class*="to-neutral-8"],
    [class*="from-neutral-9"],
    [class*="via-neutral-9"],
    [class*="to-neutral-9"],
    [class*="from-gray-8"],
    [class*="via-gray-8"],
    [class*="to-gray-8"],
    [class*="from-gray-9"],
    [class*="via-gray-9"],
    [class*="to-gray-9"],
    [class*="from-slate-8"],
    [class*="via-slate-8"],
    [class*="to-slate-8"],
    [class*="from-slate-9"],
    [class*="via-slate-9"],
    [class*="to-slate-9"],
    [class*="from-header"],
    [class*="via-header"],
    [class*="to-header"],
    [class*="from-titlebar"],
    [class*="via-titlebar"],
    [class*="to-titlebar"],
    [class*="from-panel"],
    [class*="via-panel"],
    [class*="to-panel"],
    [class*="from-tab"],
    [class*="via-tab"],
    [class*="to-tab"],
    [class*="from-toolbar"],
    [class*="via-toolbar"],
    [class*="to-toolbar"],
    [class*="from-chrome"],
    [class*="via-chrome"],
    [class*="to-chrome"],
    [class*="from-base"],
    [class*="via-base"],
    [class*="to-base"],
    [class*="from-canvas"],
    [class*="via-canvas"],
    [class*="to-canvas"] {
        background-image: none !important;
    }
    [data-agy-wp-nofade="1"],
    [data-agy-wp-nofade="1"]::before,
    [data-agy-wp-nofade="1"]::after {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
        backdrop-filter: none !important;
        -webkit-backdrop-filter: none !important;
    }
    [data-agy-wp-nofade-pseudo="1"]::before,
    [data-agy-wp-nofade-pseudo="1"]::after {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
    }
    [data-agy-wp-noshadow="1"],
    [data-agy-wp-noshadow="1"]::before,
    [data-agy-wp-noshadow="1"]::after {
        box-shadow: none !important;
        outline: none !important;
    }
    [data-testid="queued-messages-card"] {
        background-color: transparent !important;
        box-shadow: none !important;
    }
    [data-testid="queued-messages-card"] [class*="bg-secondary"],
    [data-testid="queued-messages-card"] [class*="bg-muted"],
    [data-testid="queued-messages-card"] [class*="bg-card"],
    [data-testid="queued-messages-card"] [class*="bg-background"],
    [data-testid="queued-messages-card"] [class*="bg-accent"],
    [data-testid="queued-messages-card"] [class*="bg-surface"],
    :is(#root, [data-testid="conversation-view"], [data-side-panel], [data-tiling-pane]) :is(div, section, article, aside, nav, main, header, footer, form, fieldset, li, ul, pre):not([data-browser-hole]):not([role="menu"]):not([role="listbox"]):not([role="dialog"]):not([role="alertdialog"]):not([role="tooltip"]):not([role="button"]):not([role="tab"]):not([role="radio"]):not([data-slot="popover-content"]):not([data-slot="dropdown-menu-content"]):not([data-slot="tooltip-content"]):not([data-slot="dialog-content"]):not([data-sonner-toaster]):not([data-sonner-toast]):not([data-agy-wp-action-btn="1"]):not([data-agy-wp-tab-active="1"]):not([role="menu"] *):not([role="listbox"] *):not([role="dialog"] *):not([role="alertdialog"] *):not([role="tooltip"] *):not([data-slot="popover-content"] *):not([data-slot="dropdown-menu-content"] *):not([data-slot="tooltip-content"] *):not([data-slot="dialog-content"] *):not([data-radix-popper-content-wrapper] *):not([data-floating-ui-portal] *):is(
        [class*="bg-background"],
        [class*="bg-card"],
        [class*="bg-secondary"],
        [class*="bg-muted"],
        [class*="bg-accent"],
        [class*="bg-popover"],
        [class*="bg-surface"],
        [class*="bg-sidebar"],
        [class*="bg-panel"],
        [class*="bg-header"],
        [class*="bg-toolbar"],
        [class*="bg-base"],
        [class*="bg-canvas"],
        [class*="bg-elevated"],
        [class*="bg-raised"],
        [class*="bg-subtle"],
        [class*="bg-overlay"],
        [class*="bg-zinc-8"],
        [class*="bg-zinc-9"],
        [class*="bg-neutral-8"],
        [class*="bg-neutral-9"],
        [class*="bg-gray-8"],
        [class*="bg-gray-9"],
        [class*="bg-slate-8"],
        [class*="bg-slate-9"],
        [class*="bg-stone-8"],
        [class*="bg-stone-9"]
    ) {
        background-color: transparent !important;
        background-image: none !important;
    }
    #root button:not([role="tab"]):not([role="radio"]):not([aria-selected="true"]):not([aria-pressed="true"]):not([data-state="active"]):not([data-agy-wp-action-btn="1"]):not([data-agy-wp-tab-active="1"]):not([role="tablist"] *):not([data-slot="tabs-list"] *):not([role="menu"] *):not([role="listbox"] *):not([role="dialog"] *):not([role="tooltip"] *):is(
        [class*="bg-background"],
        [class*="bg-card"],
        [class*="bg-sidebar"],
        [class*="bg-surface"]
    ) {
        background-color: transparent !important;
        background-image: none !important;
    }
    #root :is(div, span)[class*="pointer-events-none"]:is([class*="bg-gradient-to-"], [class*="bg-linear-to-"]):not([data-browser-hole]):not([role="menu"] *):not([role="dialog"] *):not([role="tooltip"] *),
    #root :is(div, span)[style*="linear-gradient"]:is([style*="transparent"], [style*="var(--"], [style*="0, 0, 0"], [style*="#000"], [style*="19, 19"], [style*="17, 17"]):not([data-browser-hole]):not([role="menu"] *):not([role="dialog"] *):not([role="tooltip"] *) {
        background-color: transparent !important;
        background-image: none !important;
    }
    [data-testid="conversation-view"] pre,
    [data-testid="conversation-view"] pre code,
    [data-testid="conversation-view"] .xterm,
    [data-testid="conversation-view"] .xterm-viewport,
    [data-testid="conversation-view"] .xterm-screen,
    [data-agy-wp-pre="1"],
    [data-agy-wp-pre="1"] code {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
    }
    [data-agy-wp-bubble="1"] {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
    }
    [data-agy-wp-btn="1"] {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
    }
    [data-agy-wp-btn="1"]:hover {
        background-color: rgba(255, 255, 255, 0.08) !important;
    }
    [data-agy-wp-tablist="1"] {
        background-color: transparent !important;
        background-image: none !important;
        box-shadow: none !important;
        border-color: rgba(255, 255, 255, 0.12) !important;
    }
    [data-agy-wp-tab-active="1"] {
        background-color: rgba(255, 255, 255, 0.12) !important;
        background-image: none !important;
        box-shadow: none !important;
    }
    [data-agy-wp-action-btn="1"] {
        background-color: rgba(0, 0, 0, 0.84) !important;
        background-image: none !important;
        color: #ffffff !important;
        opacity: 1 !important;
        border: 1px solid rgba(255, 255, 255, 0.22) !important;
        border-radius: 6px !important;
        box-shadow: 0 2px 6px rgba(0, 0, 0, 0.55) !important;
        margin-inline: 1px !important;
    }
    [data-agy-wp-action-btn="1"] svg,
    [data-agy-wp-action-btn="1"] span {
        color: #ffffff !important;
        opacity: 1 !important;
    }
    [data-agy-wp-action-btn="1"]:hover {
        background-color: #000000 !important;
        color: #ffffff !important;
        border-color: rgba(255, 255, 255, 0.45) !important;
    }
    .surface-composer-card,
    .surface-composer:not(:has(.surface-composer-card)):not(.surface-composer-card),
    [data-agy-wp-composer="1"] {
        border: 1px solid rgba(255, 255, 255, 0.24) !important;
        box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.28) !important;
    }
    .surface-composer-card:focus-within,
    .surface-composer:not(:has(.surface-composer-card)):not(.surface-composer-card):focus-within,
    [data-agy-wp-composer="1"]:focus-within {
        border-color: rgba(255, 255, 255, 0.48) !important;
    }
`;

function buildMainCSS(media) {
    const config = readConfig();
    const dim = Math.min(0.92, Math.max(0, Number.isFinite(config.dim) ? config.dim : 0.6));
    const mode = ["stretch", "contain", "center"].includes(config.mode) ? config.mode : "stretch";
    const size = mode === "stretch" ? "100% 100%" : mode === "contain" ? "contain" : "auto";
    const videoFit = mode === "stretch" ? "fill" : mode === "contain" ? "contain" : "none";
    const bgLayerCSS = media.isVideo
        ? `
        #agy-local-wallpaper-bg {
            position: fixed !important;
            top: 0 !important;
            left: 0 !important;
            right: 0 !important;
            bottom: 0 !important;
            width: 100vw !important;
            height: 100vh !important;
            margin: 0 !important;
            padding: 0 !important;
            border: 0 !important;
            box-shadow: none !important;
            z-index: -2147483647 !important;
            pointer-events: none !important;
            background-color: #131313 !important;
            overflow: hidden !important;
        }
        #agy-local-wallpaper-video {
            position: absolute !important;
            top: 0 !important;
            left: 0 !important;
            width: 100% !important;
            height: 100% !important;
            margin: 0 !important;
            padding: 0 !important;
            border: 0 !important;
            object-fit: ${videoFit} !important;
            object-position: center center !important;
            pointer-events: none !important;
            background: transparent !important;
        }
        #agy-local-wallpaper-bg::after {
            content: "" !important;
            position: absolute !important;
            top: 0 !important;
            left: 0 !important;
            right: 0 !important;
            bottom: 0 !important;
            pointer-events: none !important;
            background: rgba(19, 19, 19, ${dim.toFixed(3)}) !important;
        }
        `
        : `
        #agy-local-wallpaper-bg {
            position: fixed !important;
            top: 0 !important;
            left: 0 !important;
            right: 0 !important;
            bottom: 0 !important;
            width: 100vw !important;
            height: 100vh !important;
            margin: 0 !important;
            padding: 0 !important;
            border: 0 !important;
            box-shadow: none !important;
            z-index: -2147483647 !important;
            pointer-events: none !important;
            background-image: linear-gradient(rgba(19, 19, 19, ${dim.toFixed(3)}), rgba(19, 19, 19, ${dim.toFixed(3)})), url("${media.dataUrl}") !important;
            background-size: ${size} !important;
            background-position: center !important;
            background-repeat: no-repeat !important;
            background-color: #131313 !important;
        }
        `;
    return `
        html, body {
            background: transparent !important;
            background-color: transparent !important;
            background-image: none !important;
            color-scheme: dark !important;
        }
        ${bgLayerCSS}
        ${SHARED_RULES_CSS}
    `;
}

function buildChildFrameCSS() {
    return `
        html, body {
            background: transparent !important;
            background-color: transparent !important;
            background-image: none !important;
            color-scheme: dark !important;
        }
        ${SHARED_RULES_CSS}
    `;
}

function buildCleanerScript(css, isChildFrame, videoUrl = "") {
    return `(() => {
        const css = ${JSON.stringify(css)};
        const isChild = ${isChildFrame ? "true" : "false"};
        const videoUrl = ${JSON.stringify(videoUrl)};
        const id = "agy-local-wallpaper-style";
        const bgId = "agy-local-wallpaper-bg";
        const videoId = "agy-local-wallpaper-video";
        const ACTIVE_HOLE_SEL = '[data-browser-hole]:not([data-browser-hole="false"]):not([data-browser-hole=""])';
        const OVERLAY_SEL = [
            '[role="menu"]',
            '[role="listbox"]',
            '[role="dialog"]',
            '[role="alertdialog"]',
            '[role="tooltip"]',
            '[data-radix-popper-content-wrapper]',
            '[data-floating-ui-portal]',
            '[data-slot="popover-content"]',
            '[data-slot="dropdown-menu-content"]',
            '[data-slot="tooltip-content"]',
            '[data-slot="dialog-content"]',
            '[data-sonner-toaster]',
            '[data-sonner-toast]'
        ].join(",");
        const ANCHOR_SEL = [
            '[data-testid="conversation-view"]',
            '.surface-composer',
            '.surface-composer-card',
            '.bg-sidebar',
            '[data-tiling-pane]',
            '[data-pane-id]',
            '[data-main-content-body]',
            '[data-side-panel-body]',
            '[data-testid="queued-messages-card"]'
        ].join(",");
        const SKIP_CHAT_SEL = 'button, input, textarea, select, svg, img, video, canvas, [contenteditable="true"]';
        const NON_ROW_ACTION_ANCESTOR_SEL = [
            '[data-testid="pane-titlebar-toolbar"]',
            '[data-testid*="titlebar"]',
            '[data-testid*="toolbar"]',
            '[data-testid*="header"]',
            '[data-window-controls]',
            '[role="toolbar"]',
            '[data-main-content-header]',
            '[data-side-panel-header]',
            '.surface-composer',
            '.surface-composer-card',
            'header',
            'footer'
        ].join(",");
        const SIDEBAR_OR_LIST_SEL = '.bg-sidebar, [data-testid*="sidebar"], aside, nav, [data-side-panel], [role="listitem"], [role="treeitem"], li';
        const HOVER_OR_GRADIENT_CLS = /\\b(?:group-hover|hover|focus-within):(?:opacity|flex|inline-flex|block|visible|bg-|from-|via-|to-)|\\bopacity-0\\b|(?:^|\\s)(?:bg-gradient-to-|bg-linear-to-|from-|via-|to-)/;

        const parseAlpha = (raw) => {
            if (raw === undefined || raw === null || raw === "") return 1;
            const s = String(raw).trim();
            if (s === "none") return 0;
            if (s.endsWith("%")) return parseFloat(s) / 100;
            const n = parseFloat(s);
            return Number.isFinite(n) ? n : 1;
        };

        const parseChannel = (raw, scale = 1) => {
            if (!raw || raw === "none") return 0;
            const s = String(raw).trim();
            if (s.endsWith("%")) return (parseFloat(s) / 100) * scale;
            const n = parseFloat(s);
            return Number.isFinite(n) ? n : 0;
        };

        const parseRgbBrightness = (bg) => {
            if (!bg || bg === "none") return null;
            if (bg === "transparent") return { a: 0, level: 0, spread: 0 };
            let m = bg.match(/^rgba?\\(\\s*([\\d.%a-z]+)[,\\s]+([\\d.%a-z]+)[,\\s]+([\\d.%a-z]+)(?:\\s*[,/]\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const r = parseChannel(m[1], 255), g = parseChannel(m[2], 255), b = parseChannel(m[3], 255);
                const a = parseAlpha(m[4]);
                const max = Math.max(r, g, b), min = Math.min(r, g, b);
                return { a, level: max / 255, spread: (max - min) / 255 };
            }
            m = bg.match(/^hsla?\\(\\s*([-\\d.a-z]+)[,\\s]+([\\d.%a-z]+)[,\\s]+([\\d.%a-z]+)(?:\\s*[,/]\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const s = parseChannel(m[2], 100) / 100;
                const l = parseChannel(m[3], 100) / 100;
                const a = parseAlpha(m[4]);
                return { a, level: l, spread: s * Math.min(l, 1 - l) * 2 };
            }
            m = bg.match(/^color\\(\\s*[a-z0-9-]+\\s+([-\\d.%a-z]+)\\s+([-\\d.%a-z]+)\\s+([-\\d.%a-z]+)(?:\\s*\\/\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const r = Math.max(0, parseChannel(m[1], 1)), g = Math.max(0, parseChannel(m[2], 1)), b = Math.max(0, parseChannel(m[3], 1));
                const a = parseAlpha(m[4]);
                const max = Math.max(r, g, b), min = Math.min(r, g, b);
                return { a, level: max, spread: max - min };
            }
            m = bg.match(/^oklch\\(\\s*([\\d.%a-z]+)\\s+([\\d.%a-z]+)\\s+[-\\d.a-z]+(?:\\s*\\/\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const l = parseChannel(m[1], 1);
                const c = parseChannel(m[2], 0.4);
                const a = parseAlpha(m[3]);
                return { a, level: l * 0.75, spread: c * 2 };
            }
            m = bg.match(/^oklab\\(\\s*([\\d.%a-z]+)\\s+([-\\d.%a-z]+)\\s+([-\\d.%a-z]+)(?:\\s*\\/\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const l = parseChannel(m[1], 1);
                const ca = Math.abs(parseChannel(m[2], 0.4)), cb = Math.abs(parseChannel(m[3], 0.4));
                const a = parseAlpha(m[4]);
                return { a, level: l * 0.75, spread: Math.max(ca, cb) * 2.5 };
            }
            m = bg.match(/^lab\\(\\s*([\\d.%a-z]+)\\s+([-\\d.%a-z]+)\\s+([-\\d.%a-z]+)(?:\\s*\\/\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const l = parseChannel(m[1], 100) / 100;
                const ca = Math.abs(parseChannel(m[2], 125)) / 125, cb = Math.abs(parseChannel(m[3], 125)) / 125;
                const a = parseAlpha(m[4]);
                return { a, level: l * 0.85, spread: Math.max(ca, cb) };
            }
            m = bg.match(/^lch\\(\\s*([\\d.%a-z]+)\\s+([\\d.%a-z]+)\\s+[-\\d.a-z]+(?:\\s*\\/\\s*([\\d.%a-z]+))?\\s*\\)$/i);
            if (m) {
                const l = parseChannel(m[1], 100) / 100;
                const c = parseChannel(m[2], 150) / 150;
                const a = parseAlpha(m[3]);
                return { a, level: l * 0.85, spread: c };
            }
            return null;
        };

        const isNeutralDarkBg = (bg) => {
            const parsed = parseRgbBrightness(bg);
            if (!parsed) return false;
            return parsed.a > 0.12 && parsed.level <= 0.32 && parsed.spread <= 0.10;
        };

        const COLOR_FN_RE = /(?:rgba?|hsla?|color|oklch|oklab|lab|lch)\\([^()]*\\)/gi;

        const isDarkNeutralGradient = (bgImage) => {
            if (!bgImage || !bgImage.includes("linear-gradient(")) return false;
            const tokens = bgImage.match(COLOR_FN_RE);
            if (!tokens || tokens.length === 0) return false;
            let visibleStops = 0;
            for (const tok of tokens) {
                const parsed = parseRgbBrightness(tok.trim());
                if (!parsed) continue;
                if (parsed.a <= 0.10) continue;
                visibleStops++;
                if (parsed.level > 0.36 || parsed.spread > 0.12) return false;
            }
            return visibleStops > 0;
        };

        const hasTransparentGradientStop = (bgImage) => {
            if (!bgImage || !bgImage.includes("linear-gradient(")) return false;
            if (/\\btransparent\\b/i.test(bgImage)) return true;
            const tokens = bgImage.match(COLOR_FN_RE);
            if (!tokens) return false;
            for (const tok of tokens) {
                const parsed = parseRgbBrightness(tok.trim());
                if (parsed && parsed.a <= 0.05) return true;
            }
            return false;
        };

        const isDarkNeutralBoxShadow = (shadow) => {
            if (!shadow || shadow === "none") return false;
            const tokens = shadow.match(COLOR_FN_RE);
            if (!tokens || tokens.length === 0) return false;
            let visible = 0;
            for (const tok of tokens) {
                const parsed = parseRgbBrightness(tok.trim());
                if (!parsed || parsed.a <= 0.10) continue;
                visible++;
                if (parsed.level > 0.36 || parsed.spread > 0.12) return false;
            }
            return visible > 0;
        };

        const isProtectedOverlay = (el) => {
            if (!el || el.nodeType !== 1) return true;
            return Boolean(el.closest(OVERLAY_SEL));
        };

        const isVisuallyHidden = (el) => {
            if (!el || el.nodeType !== 1) return false;
            const cls = typeof el.className === "string" ? el.className : "";
            if (/\\bsr-only\\b/.test(cls)) return true;
            const cs = getComputedStyle(el);
            if (cs.display === "none" || cs.visibility === "hidden") return true;
            if (cs.position === "absolute" && cs.overflow === "hidden" && parseFloat(cs.width) <= 1 && parseFloat(cs.height) <= 1) return true;
            return false;
        };

        const hasVisibleText = (root) => {
            if (!root) return false;
            if (typeof document.createTreeWalker === "function" && typeof NodeFilter !== "undefined") {
                const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
                let node;
                while ((node = walker.nextNode())) {
                    if (!node.nodeValue || !node.nodeValue.trim()) continue;
                    let p = node.parentElement;
                    let hidden = false;
                    while (p && p !== root) {
                        if (isVisuallyHidden(p)) {
                            hidden = true;
                            break;
                        }
                        p = p.parentElement;
                    }
                    if (!hidden) return true;
                }
                return false;
            }
            return Boolean((root.textContent || "").trim());
        };

        const markSurface = (el) => {
            if (!el || el === document.body || el === document.documentElement || el.id === bgId) return;
            if (isProtectedOverlay(el)) return;
            if (el.dataset.agyWpSurface !== "1") {
                el.dataset.agyWpSurface = "1";
            }
        };

        const markNoFade = (el) => {
            if (!el || el === document.body || el === document.documentElement || el.id === bgId) return;
            if (isProtectedOverlay(el) || el.matches('button, [role="button"], [data-browser-hole]')) return;
            if (el.dataset.agyWpNofade !== "1") {
                el.dataset.agyWpNofade = "1";
            }
            if (el.hasAttribute && el.hasAttribute("style")) {
                const raw = el.getAttribute("style") || "";
                if (raw.includes("gradient") || raw.includes("background")) {
                    if (el.style.backgroundImage !== "none") {
                        el.style.setProperty("background-image", "none", "important");
                    }
                    if (el.style.backgroundColor !== "transparent") {
                        el.style.setProperty("background-color", "transparent", "important");
                    }
                }
            }
        };

        const ensureWallpaperLayer = () => {
            if (isChild) return null;
            let bgEl = document.getElementById(bgId);
            if (!bgEl || bgEl.tagName !== "DIV") {
                if (bgEl) bgEl.remove();
                bgEl = document.createElement("div");
                bgEl.id = bgId;
                bgEl.setAttribute("aria-hidden", "true");
            }
            const host = document.body || document.documentElement;
            if (host && bgEl.parentElement !== host) {
                host.appendChild(bgEl);
            }
            if (videoUrl) {
                let vid = document.getElementById(videoId);
                if (!vid || vid.tagName !== "VIDEO") {
                    if (vid) vid.remove();
                    vid = document.createElement("video");
                    vid.id = videoId;
                    vid.muted = true;
                    vid.defaultMuted = true;
                    vid.loop = true;
                    vid.autoplay = true;
                    vid.playsInline = true;
                    vid.disablePictureInPicture = true;
                    vid.preload = "auto";
                    vid.setAttribute("muted", "");
                    vid.setAttribute("loop", "");
                    vid.setAttribute("autoplay", "");
                    vid.setAttribute("playsinline", "");
                    vid.setAttribute("aria-hidden", "true");
                    const kickPlay = () => {
                        if (vid && vid.paused) {
                            const p = vid.play && vid.play();
                            if (p && typeof p.catch === "function") p.catch(() => {});
                        }
                    };
                    if (typeof vid.addEventListener === "function") {
                        vid.addEventListener("loadedmetadata", () => {
                            console.log("AGYDIAG video ready " + vid.videoWidth + "x" + vid.videoHeight);
                            kickPlay();
                        }, { once: true });
                        vid.addEventListener("canplay", kickPlay);
                        vid.addEventListener("error", () => {
                            const err = vid.error;
                            console.log("AGYDIAG video error code=" + (err ? err.code : "?") + " msg=" + (err ? err.message : ""));
                        });
                    }
                    if (!window.__agyWallpaperVisListenerInstalled && typeof document.addEventListener === "function") {
                        window.__agyWallpaperVisListenerInstalled = true;
                        document.addEventListener("visibilitychange", () => {
                            const activeVid = document.getElementById(videoId);
                            if (activeVid && !document.hidden && activeVid.paused) {
                                const p = activeVid.play && activeVid.play();
                                if (p && typeof p.catch === "function") p.catch(() => {});
                            }
                        });
                    }
                }
                if (vid.parentElement !== bgEl) {
                    bgEl.appendChild(vid);
                }
                if (vid.getAttribute("src") !== videoUrl) {
                    vid.setAttribute("src", videoUrl);
                    vid.src = videoUrl;
                    const p = vid.play && vid.play();
                    if (p && typeof p.catch === "function") p.catch(() => {});
                }
            } else {
                const oldVid = document.getElementById(videoId);
                if (oldVid) oldVid.remove();
            }
            return bgEl;
        };

        const roundPx = (v) => Math.round(v * 10) / 10;

        const buildHoleRectPath = (l, t, r, b, rad) => {
            const clamped = Math.min(rad, (r - l) / 2, (b - t) / 2);
            if (clamped >= 1) {
                const c = roundPx(clamped);
                return (
                    "M " + roundPx(l + c) + " " + t +
                    " H " + roundPx(r - c) +
                    " A " + c + " " + c + " 0 0 1 " + r + " " + roundPx(t + c) +
                    " V " + roundPx(b - c) +
                    " A " + c + " " + c + " 0 0 1 " + roundPx(r - c) + " " + b +
                    " H " + roundPx(l + c) +
                    " A " + c + " " + c + " 0 0 1 " + l + " " + roundPx(b - c) +
                    " V " + roundPx(t + c) +
                    " A " + c + " " + c + " 0 0 1 " + roundPx(l + c) + " " + t +
                    " Z"
                );
            }
            return "M " + l + " " + t + " H " + r + " V " + b + " H " + l + " Z";
        };

        let holeResizeObserver = null;
        const observedHoles = new Set();

        const syncBrowserHoles = () => {
            if (isChild) return;
            const bgEl = ensureWallpaperLayer();
            if (!bgEl) return;
            const holes = Array.from(document.querySelectorAll(ACTIVE_HOLE_SEL));
            if (holeResizeObserver) {
                const currentSet = new Set(holes);
                for (const oldHole of observedHoles) {
                    if (!currentSet.has(oldHole)) {
                        try { holeResizeObserver.unobserve(oldHole); } catch {}
                        observedHoles.delete(oldHole);
                    }
                }
                for (const h of holes) {
                    if (!observedHoles.has(h)) {
                        try { holeResizeObserver.observe(h); } catch {}
                        observedHoles.add(h);
                    }
                }
            }
            const bgRect = typeof bgEl.getBoundingClientRect === "function"
                ? bgEl.getBoundingClientRect()
                : { left: 0, top: 0, width: window.innerWidth || 0, height: window.innerHeight || 0 };
            const vw = Math.ceil(Math.max(bgRect.width || 0, window.innerWidth || 0));
            const vh = Math.ceil(Math.max(bgRect.height || 0, window.innerHeight || 0));
            const holePaths = [];
            if (vw > 0 && vh > 0) {
                for (const hole of holes) {
                    if (isProtectedOverlay(hole)) continue;
                    const hcs = getComputedStyle(hole);
                    if (hcs.display === "none" || hcs.visibility === "hidden" || parseFloat(hcs.opacity) === 0) continue;
                    const rect = hole.getBoundingClientRect();
                    if (rect.width < 2 || rect.height < 2) continue;
                    const l = Math.max(0, roundPx(rect.left - bgRect.left));
                    const t = Math.max(0, roundPx(rect.top - bgRect.top));
                    const r = Math.min(vw, roundPx(rect.right - bgRect.left));
                    const b = Math.min(vh, roundPx(rect.bottom - bgRect.top));
                    if (r - l < 2 || b - t < 2) continue;
                    const rad = parseFloat(hcs.borderTopLeftRadius) || 0;
                    holePaths.push(buildHoleRectPath(l, t, r, b, rad));
                    let p = hole.parentElement;
                    while (p && p !== document.body && p !== document.documentElement) {
                        if (!isProtectedOverlay(p)) markSurface(p);
                        p = p.parentElement;
                    }
                }
            }
            const nextClip = holePaths.length > 0
                ? 'path(evenodd, "M 0 0 H ' + vw + ' V ' + vh + ' H 0 Z ' + holePaths.join(" ") + '")'
                : "";
            if (nextClip !== (bgEl.dataset.agyWpClip || "")) {
                bgEl.dataset.agyWpClip = nextClip;
                if (nextClip) {
                    bgEl.style.setProperty("clip-path", nextClip, "important");
                } else {
                    bgEl.style.removeProperty("clip-path");
                }
            }
        };

        const getRootScope = () => (isChild ? [document.body] : Array.from(document.querySelectorAll('#root')));

        const apply = () => {
            let style = document.getElementById(id);
            if (!style || style.tagName !== "STYLE") {
                if (style) style.remove();
                style = document.createElement("style");
                style.id = id;
                style.textContent = css;
                (document.head ?? document.documentElement).appendChild(style);
                return true;
            }
            if (style.textContent !== css) style.textContent = css;
            return false;
        };

        const CHROME_BAR_SEL = '[data-testid="pane-titlebar-toolbar"], [data-main-content-header], [data-side-panel-header], [role="tablist"], header, nav';

        const checkPseudoFades = (el) => {
            if (!el || el.dataset.agyWpNofadePseudo === "1" || el.id === bgId || isProtectedOverlay(el)) return;
            const isBtn = el.matches('button, [role="button"]');
            for (const pseudo of ["::before", "::after"]) {
                try {
                    const pcs = getComputedStyle(el, pseudo);
                    if (pcs.content === "none") continue;
                    const pbg = pcs.backgroundImage;
                    const hasGrad =
                        pbg &&
                        pbg.includes("linear-gradient(") &&
                        (isDarkNeutralGradient(pbg) ||
                            (hasTransparentGradientStop(pbg) &&
                                (pcs.pointerEvents === "none" || pcs.position === "absolute" || pcs.position === "sticky" || pcs.position === "fixed")));
                    const hasSolidDarkBg =
                        !isBtn &&
                        isNeutralDarkBg(pcs.backgroundColor) &&
                        (pcs.width === "auto" || parseFloat(pcs.width) > 12 || parseFloat(pcs.height) > 12 || Number.isNaN(parseFloat(pcs.width)));
                    const hasDarkShadow = !isBtn && isDarkNeutralBoxShadow(pcs.boxShadow);
                    if (hasGrad || hasSolidDarkBg || hasDarkShadow) {
                        el.dataset.agyWpNofadePseudo = "1";
                        return;
                    }
                } catch {}
            }
        };

        const killFadesIn = (container) => {
            if (!container) return;
            const inlineNodes = container.querySelectorAll('[style*="linear-gradient"]');
            for (const el of inlineNodes) {
                if (el === document.body || el === document.documentElement || el.id === bgId || isProtectedOverlay(el)) continue;
                if (el.matches('button, [role="button"], [data-browser-hole]') || el.closest('[data-browser-hole]')) continue;
                const bg = el.style.background || el.style.backgroundImage || "";
                const cs = getComputedStyle(el);
                const isEmptyStrip = el.children.length === 0 && !(el.textContent || "").trim();
                if (
                    isDarkNeutralGradient(cs.backgroundImage) ||
                    (isEmptyStrip && (cs.pointerEvents === "none" || hasTransparentGradientStop(cs.backgroundImage) || bg.includes("transparent"))) ||
                    (bg.includes("linear-gradient") &&
                        /(?:var\\(--(?:background|sidebar|card|muted|accent|surface|popover|header|titlebar|panel|tab|toolbar|chrome|base|canvas)|0,\\s*0,\\s*0|#000|black|19,\\s*19)/i.test(bg))
                ) {
                    markNoFade(el);
                }
            }
            const candidates = container.querySelectorAll('div, span, a, li, aside, nav, section, header, footer, i');
            for (const el of candidates) {
                if (el.id === bgId || isProtectedOverlay(el)) continue;
                if (el.matches('[data-browser-hole]') || el.closest('[data-browser-hole]')) continue;
                const cs = getComputedStyle(el);
                const isEmptyStrip = el.children.length === 0 && !(el.textContent || "").trim();
                const inChromeBar = Boolean(el.matches(CHROME_BAR_SEL) || el.closest(CHROME_BAR_SEL));
                if (el.dataset.agyWpNofade !== "1" && cs.backgroundImage && cs.backgroundImage.includes("linear-gradient(")) {
                    const inConv = Boolean(el.closest('[data-testid="conversation-view"]'));
                    const isOverlayPos = cs.pointerEvents === "none" || cs.position === "absolute" || cs.position === "sticky" || cs.position === "fixed";
                    if (
                        isDarkNeutralGradient(cs.backgroundImage) ||
                        (isEmptyStrip && isOverlayPos && hasTransparentGradientStop(cs.backgroundImage)) ||
                        ((inConv || inChromeBar) && isOverlayPos)
                    ) {
                        markNoFade(el);
                    }
                }
                if (
                    el.dataset.agyWpNofadePseudo !== "1" &&
                    (inChromeBar ||
                        cs.position !== "static" ||
                        cs.overflowX !== "visible" ||
                        cs.overflowY !== "visible")
                ) {
                    checkPseudoFades(el);
                }
                if (
                    el.dataset.agyWpNoshadow !== "1" &&
                    el.dataset.agyWpActionBtn !== "1" &&
                    !el.matches('button, [role="button"]') &&
                    cs.boxShadow &&
                    cs.boxShadow !== "none" &&
                    (inChromeBar || (isEmptyStrip && (cs.pointerEvents === "none" || cs.position === "absolute"))) &&
                    isDarkNeutralBoxShadow(cs.boxShadow)
                ) {
                    el.dataset.agyWpNoshadow = "1";
                }
            }
        };

        const killFades = () => {
            if (document.body) {
                killFadesIn(document.body);
            } else {
                for (const container of getRootScope()) {
                    killFadesIn(container);
                }
            }
        };

        const isInWindowTitlebar = (el) => {
            let cur = el;
            let depth = 0;
            while (cur && depth < 5 && cur !== document.body && cur !== document.documentElement) {
                const cs = getComputedStyle(cur);
                const region = cs.webkitAppRegion || cs.appRegion || "";
                if (region === "drag" || region === "no-drag") return true;
                cur = cur.parentElement;
                depth++;
            }
            return false;
        };

        const isCompactIconButton = (btn) => {
            if (!btn || btn.nodeType !== 1) return false;
            if (btn.dataset.agyWpTabActive === "1" || isProtectedOverlay(btn)) return false;
            if (btn.closest('[data-browser-hole], ' + NON_ROW_ACTION_ANCESTOR_SEL)) return false;
            if (isInWindowTitlebar(btn)) return false;
            if (!btn.querySelector("svg")) return false;
            if (btn.querySelector("img, video, canvas, table, pre")) return false;
            if (hasVisibleText(btn)) return false;
            if (typeof btn.getBoundingClientRect === "function") {
                const rect = btn.getBoundingClientRect();
                if (typeof rect.top === "number" && rect.bottom > 0 && rect.top < 48) {
                    return false;
                }
                if ((rect.width > 0 || rect.height > 0) && (rect.width > 38 || rect.height > 38)) {
                    return false;
                }
            }
            return true;
        };

        const hasPseudoDarkGradient = (el) => {
            try {
                const beforeBg = getComputedStyle(el, "::before").backgroundImage;
                if (isDarkNeutralGradient(beforeBg)) return true;
                const afterBg = getComputedStyle(el, "::after").backgroundImage;
                if (isDarkNeutralGradient(afterBg)) return true;
            } catch {}
            return false;
        };

        const cleanActionOverlaysIn = (container) => {
            if (!container) return;
            const processedRoots = new Set();
            const btns = container.querySelectorAll('button, [role="button"]');
            for (const btn of btns) {
                if (!isCompactIconButton(btn)) continue;
                let cur = btn.parentElement;
                let bestOverlay = null;
                let depth = 0;
                while (
                    cur &&
                    depth < 4 &&
                    cur !== document.body &&
                    cur !== document.documentElement &&
                    !cur.matches('#root, ul, ol, nav, aside, main, section, [data-testid="conversation-view"]')
                ) {
                    if (isProtectedOverlay(cur) || cur.matches(NON_ROW_ACTION_ANCESTOR_SEL)) break;
                    if (hasVisibleText(cur)) break;
                    const cs = getComputedStyle(cur);
                    if (cs.position === "fixed") break;
                    const cls = typeof cur.className === "string" ? cur.className : "";
                    const parentRow = cur.parentElement;
                    const parentHasText = Boolean(parentRow && hasVisibleText(parentRow));
                    const parentRect = parentRow && typeof parentRow.getBoundingClientRect === "function"
                        ? parentRow.getBoundingClientRect()
                        : null;
                    const isCompactRowParent = Boolean(
                        parentHasText && (!parentRect || parentRect.height === 0 || parentRect.height <= 68)
                    );
                    const isPositioned = cs.position === "absolute" || cs.position === "sticky";
                    const hasGradOrBg =
                        isDarkNeutralGradient(cs.backgroundImage) ||
                        hasPseudoDarkGradient(cur) ||
                        isNeutralDarkBg(cs.backgroundColor) ||
                        HOVER_OR_GRADIENT_CLS.test(cls);
                    const isHiddenHoverBar = parseFloat(cs.opacity) === 0 || cs.visibility === "hidden";
                    if (
                        isCompactRowParent &&
                        (isDarkNeutralGradient(cs.backgroundImage) ||
                            hasPseudoDarkGradient(cur) ||
                            isPositioned ||
                            hasGradOrBg ||
                            isHiddenHoverBar)
                    ) {
                        bestOverlay = cur;
                    }
                    cur = cur.parentElement;
                    depth++;
                }
                if (!bestOverlay || processedRoots.has(bestOverlay)) continue;
                const actionBtns = Array.from(bestOverlay.querySelectorAll('button, [role="button"]')).filter(isCompactIconButton);
                if (actionBtns.length === 0 || actionBtns.length > 3) continue;
                processedRoots.add(bestOverlay);

                markNoFade(bestOverlay);
                for (const desc of bestOverlay.querySelectorAll('div, span, a')) {
                    if (desc.matches('button, [role="button"]')) continue;
                    markNoFade(desc);
                }
                const parentRow = bestOverlay.parentElement;
                if (parentRow && !isProtectedOverlay(parentRow)) {
                    if (hasPseudoDarkGradient(parentRow) && parentRow.dataset.agyWpNofadePseudo !== "1") {
                        parentRow.dataset.agyWpNofadePseudo = "1";
                    }
                    for (const sib of [bestOverlay.previousElementSibling, bestOverlay.nextElementSibling]) {
                        if (!sib || sib === bestOverlay || isProtectedOverlay(sib)) continue;
                        if (hasPseudoDarkGradient(sib) && sib.dataset.agyWpNofadePseudo !== "1") {
                            sib.dataset.agyWpNofadePseudo = "1";
                        }
                        if (sib.matches('button, [role="button"]') || hasVisibleText(sib)) continue;
                        const sibCs = getComputedStyle(sib);
                        const sibCls = typeof sib.className === "string" ? sib.className : "";
                        if (
                            isDarkNeutralGradient(sibCs.backgroundImage) ||
                            isNeutralDarkBg(sibCs.backgroundColor) ||
                            sibCs.pointerEvents === "none" ||
                            HOVER_OR_GRADIENT_CLS.test(sibCls)
                        ) {
                            markNoFade(sib);
                        }
                    }
                }
                for (const actionBtn of actionBtns) {
                    if (actionBtn.dataset.agyWpBtn) delete actionBtn.dataset.agyWpBtn;
                    if (actionBtn.dataset.agyWpBubble) delete actionBtn.dataset.agyWpBubble;
                    if (actionBtn.dataset.agyWpSurface) delete actionBtn.dataset.agyWpSurface;
                    if (actionBtn.dataset.agyWpNofade) delete actionBtn.dataset.agyWpNofade;
                    if (actionBtn.dataset.agyWpActionBtn !== "1") {
                        actionBtn.dataset.agyWpActionBtn = "1";
                    }
                }
            }
        };

        const cleanActionOverlays = () => {
            for (const container of getRootScope()) {
                cleanActionOverlaysIn(container);
            }
        };

        const cleanSplitAndAncestors = () => {
            const anchors = document.querySelectorAll(ANCHOR_SEL);
            const visited = new Set();
            for (const anchor of anchors) {
                let cur = anchor;
                while (cur && cur !== document.body && cur !== document.documentElement) {
                    if (visited.has(cur)) break;
                    visited.add(cur);
                    if (!isProtectedOverlay(cur)) {
                        const cs = getComputedStyle(cur);
                        if (
                            isNeutralDarkBg(cs.backgroundColor) ||
                            cur.matches('[data-tiling-pane], [data-pane-id], [data-panel], [data-side-panel], [data-main-content]')
                        ) {
                            markSurface(cur);
                        }
                        if (
                            cur.parentElement &&
                            cur.parentElement !== document.body &&
                            !cur.matches('#root, .agy-shell, .agy-inset-shell')
                        ) {
                            for (const sib of cur.parentElement.children) {
                                if (sib === cur || isProtectedOverlay(sib)) continue;
                                if (sib.matches('button, input, textarea, select, [data-browser-hole]')) {
                                    continue;
                                }
                                const sibCs = getComputedStyle(sib);
                                if (sibCs.position === "fixed") continue;
                                if (isNeutralDarkBg(sibCs.backgroundColor)) {
                                    markSurface(sib);
                                }
                                for (const child of sib.children) {
                                    if (child.dataset.agyWpSurface === "1" || isProtectedOverlay(child)) continue;
                                    if (child.matches(SKIP_CHAT_SEL) || child.matches('[data-browser-hole]')) continue;
                                    const childCs = getComputedStyle(child);
                                    if (childCs.position === "fixed") continue;
                                    if (isNeutralDarkBg(childCs.backgroundColor)) {
                                        markSurface(child);
                                    }
                                }
                            }
                        }
                    }
                    cur = cur.parentElement;
                }
            }
        };

        const cleanSegmentedSwitches = () => {
            const groups = new Set(
                document.querySelectorAll('[role="tablist"], [data-slot="tabs-list"], [role="radiogroup"]')
            );
            for (const btn of document.querySelectorAll('button, [role="tab"], [role="radio"]')) {
                const txt = (btn.textContent || "").trim();
                if (txt === "Preview" || txt === "Raw") {
                    if (btn.parentElement) groups.add(btn.parentElement);
                }
            }
            for (const group of groups) {
                if (isProtectedOverlay(group)) continue;
                const gCs = getComputedStyle(group);
                if (gCs.position === "fixed") continue;
                const buttons = Array.from(group.children).filter((c) =>
                    c.matches('button, [role="tab"], [role="radio"], [role="button"]')
                );
                if (buttons.length < 2 || buttons.length > 6) continue;
                if (group.dataset.agyWpTablist !== "1" && isNeutralDarkBg(gCs.backgroundColor)) {
                    group.dataset.agyWpTablist = "1";
                }
                const textLevels = buttons.map((b) => {
                    const p = parseRgbBrightness(getComputedStyle(b).color);
                    return p ? p.level : 0;
                });
                const maxText = Math.max(...textLevels);
                const hasTextContrast = textLevels.some((lv) => maxText - lv > 0.12);
                const bgLevels = buttons.map((b) => {
                    const p = parseRgbBrightness(getComputedStyle(b).backgroundColor);
                    return p && p.a > 0.15 ? p.level : -1;
                });
                const maxBg = Math.max(...bgLevels);
                buttons.forEach((b, idx) => {
                    const cls = typeof b.className === "string" ? b.className : "";
                    const selected =
                        b.getAttribute("aria-selected") === "true" ||
                        b.getAttribute("aria-pressed") === "true" ||
                        b.getAttribute("aria-checked") === "true" ||
                        b.getAttribute("data-state") === "active" ||
                        (hasTextContrast && textLevels[idx] === maxText) ||
                        (!hasTextContrast && /bg-(?:background|card|secondary|raised|zinc-8|neutral-8)/.test(cls)) ||
                        (!hasTextContrast && maxBg >= 0 && bgLevels[idx] === maxBg && bgLevels.some((lv) => lv !== maxBg));
                    if (selected) {
                        if (b.dataset.agyWpBtn) delete b.dataset.agyWpBtn;
                        if (b.dataset.agyWpTabActive !== "1") b.dataset.agyWpTabActive = "1";
                    } else {
                        if (b.dataset.agyWpTabActive) delete b.dataset.agyWpTabActive;
                        if (b.dataset.agyWpBtn !== "1") b.dataset.agyWpBtn = "1";
                    }
                });
            }
        };

        const PANEL_NODE_SEL = 'div, section, article, aside, nav, main, pre, header, footer, form, fieldset, li, ul';
        const BUTTON_NODE_SEL = 'button, [role="button"], a[class*="bg-"]';

        const cleanPanelElement = (el) => {
            if (!el || el.nodeType !== 1 || el === document.body || el === document.documentElement || el.id === bgId || el.id === id) return;
            if (
                el.matches(SKIP_CHAT_SEL) ||
                el.matches('[data-browser-hole]') ||
                el.closest('[data-browser-hole], ' + OVERLAY_SEL)
            ) {
                return;
            }
            const cs = getComputedStyle(el);
            if (cs.position === "fixed") {
                const z = parseInt(cs.zIndex, 10);
                const rect = typeof el.getBoundingClientRect === "function" ? el.getBoundingClientRect() : null;
                const inRoot = Boolean(isChild || el.closest('#root'));
                const isEdgeBar = Boolean(
                    inRoot &&
                    rect &&
                    ((rect.height > 0 && rect.height <= 36 && rect.width >= 200) ||
                        (rect.width > 0 && rect.width <= 36 && rect.height >= 200))
                );
                if (!isEdgeBar && (Number.isFinite(z) ? z >= 30 : true)) return;
            }
            if (el.tagName === "PRE") {
                if (el.dataset.agyWpPre !== "1") el.dataset.agyWpPre = "1";
                return;
            }
            if (
                el.dataset.agyWpNofade !== "1" &&
                cs.backgroundImage &&
                cs.backgroundImage.includes("linear-gradient(") &&
                isDarkNeutralGradient(cs.backgroundImage)
            ) {
                markNoFade(el);
            }
            if (
                el.dataset.agyWpBubble !== "1" &&
                el.dataset.agyWpSurface !== "1" &&
                el.dataset.agyWpTablist !== "1" &&
                el.dataset.agyWpNofade !== "1" &&
                el.dataset.agyWpActionBtn !== "1" &&
                isNeutralDarkBg(cs.backgroundColor)
            ) {
                el.dataset.agyWpBubble = "1";
            }
            if (
                el.dataset.agyWpNoshadow !== "1" &&
                el.dataset.agyWpActionBtn !== "1" &&
                el.dataset.agyWpComposer !== "1" &&
                !el.matches('.surface-composer, .surface-composer-card') &&
                ((el.dataset.agyWpBubble !== "1" &&
                    el.dataset.agyWpSurface !== "1" &&
                    el.dataset.agyWpNofade !== "1" &&
                    cs.boxShadow &&
                    cs.boxShadow !== "none" &&
                    isDarkNeutralBoxShadow(cs.boxShadow)) ||
                    (parseFloat(cs.outlineWidth) >= 4 && isNeutralDarkBg(cs.outlineColor)))
            ) {
                el.dataset.agyWpNoshadow = "1";
            }
            if (
                el.dataset.agyWpNofadePseudo !== "1" &&
                (cs.position !== "static" || cs.overflowX !== "visible" || cs.overflowY !== "visible")
            ) {
                checkPseudoFades(el);
            }
        };

        const cleanButtonElement = (btn) => {
            if (!btn || btn.nodeType !== 1 || btn.id === bgId || btn.id === id) return;
            if (
                btn.dataset.agyWpBtn === "1" ||
                btn.dataset.agyWpTabActive === "1" ||
                btn.dataset.agyWpActionBtn === "1" ||
                isProtectedOverlay(btn)
            ) {
                return;
            }
            if (btn.closest('[data-browser-hole]')) return;
            const cs = getComputedStyle(btn);
            if (cs.position === "fixed") return;
            const text = (btn.textContent || "").trim();
            const aria = (btn.getAttribute("aria-label") || "").trim();
            const isNewConv = /^\\+?\\s*new\\s+conversation$/i.test(text) || /new\\s+conversation/i.test(aria);
            if (isNewConv || isNeutralDarkBg(cs.backgroundColor)) {
                btn.dataset.agyWpBtn = "1";
            }
        };

        const cleanSubtreeSync = (root, budget) => {
            if (!root || root.nodeType !== 1 || budget.left <= 0) return;
            if (root === document.body || root === document.documentElement || root.id === bgId || root.id === id) return;
            if (isProtectedOverlay(root) || root.matches('[data-browser-hole]') || root.closest('[data-browser-hole]')) return;
            budget.left--;
            if (root.matches(PANEL_NODE_SEL)) {
                cleanPanelElement(root);
            } else if (root.matches('span, a, i')) {
                const cs = getComputedStyle(root);
                if (cs.backgroundImage && cs.backgroundImage.includes("linear-gradient(") && isDarkNeutralGradient(cs.backgroundImage)) {
                    markNoFade(root);
                }
            }
            if (root.matches(BUTTON_NODE_SEL)) {
                cleanButtonElement(root);
            }
            if (budget.left <= 0) return;
            const panels = root.querySelectorAll(PANEL_NODE_SEL + ', span');
            for (const el of panels) {
                if (budget.left <= 0) break;
                budget.left--;
                if (el.tagName === "SPAN") {
                    if (el.dataset.agyWpNofade !== "1" && !isProtectedOverlay(el)) {
                        const cs = getComputedStyle(el);
                        if (cs.backgroundImage && cs.backgroundImage.includes("linear-gradient(") && isDarkNeutralGradient(cs.backgroundImage)) {
                            markNoFade(el);
                        }
                    }
                } else {
                    cleanPanelElement(el);
                }
            }
            const btns = root.querySelectorAll(BUTTON_NODE_SEL);
            for (const btn of btns) {
                if (budget.left <= 0) break;
                budget.left--;
                cleanButtonElement(btn);
            }
        };

        const cleanPanelsCardsAndButtons = () => {
            const containers = document.body ? [document.body] : getRootScope();
            for (const container of containers) {
                if (!container) continue;
                const nodes = container.querySelectorAll(PANEL_NODE_SEL);
                for (const el of nodes) {
                    cleanPanelElement(el);
                }
                const btns = container.querySelectorAll(BUTTON_NODE_SEL);
                for (const btn of btns) {
                    cleanButtonElement(btn);
                }
            }
        };

        const markComposerBoxes = () => {
            for (const container of getRootScope()) {
                if (!container) continue;
                const inputs = container.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]');
                for (const input of inputs) {
                    if (isProtectedOverlay(input)) continue;
                    if (input.closest('[data-browser-hole], .bg-sidebar, aside, nav, header, [data-testid="pane-titlebar-toolbar"]')) continue;
                    const existing = input.closest('.surface-composer-card') || input.closest('.surface-composer');
                    if (existing) {
                        const ecs = getComputedStyle(existing);
                        if ((parseFloat(ecs.borderTopLeftRadius) || 0) < 4) {
                            existing.style.setProperty("border-radius", "16px", "important");
                        }
                        continue;
                    }
                    let cur = input.parentElement;
                    let candidate = null;
                    let depth = 0;
                    while (
                        cur &&
                        depth < 6 &&
                        cur !== document.body &&
                        cur !== document.documentElement &&
                        !cur.matches('#root, main, [data-testid="conversation-view"], .agy-home, [data-tiling-pane], [data-main-content-body], [data-side-panel-body]')
                    ) {
                        if (isProtectedOverlay(cur)) break;
                        const rect = typeof cur.getBoundingClientRect === "function" ? cur.getBoundingClientRect() : null;
                        if (rect && rect.height > 420) break;
                        const btnCount = cur.querySelectorAll('button, [role="button"]').length;
                        if (btnCount >= 2 && (!rect || rect.height === 0 || rect.height >= 44)) {
                            const ccs = getComputedStyle(cur);
                            const rad = parseFloat(ccs.borderTopLeftRadius) || 0;
                            const cls = typeof cur.className === "string" ? cur.className : "";
                            if (!candidate) candidate = cur;
                            if (rad >= 6 || /\\brounded(?:-[a-z0-9\\[\\]]+)?\\b/.test(cls) || cur.tagName === "FORM") {
                                candidate = cur;
                                break;
                            }
                        }
                        cur = cur.parentElement;
                        depth++;
                    }
                    if (candidate && !candidate.closest('[data-agy-wp-composer="1"]')) {
                        if (candidate.dataset.agyWpComposer !== "1") {
                            candidate.dataset.agyWpComposer = "1";
                        }
                        if (candidate.dataset.agyWpNoshadow) {
                            delete candidate.dataset.agyWpNoshadow;
                        }
                        const ccs = getComputedStyle(candidate);
                        if ((parseFloat(ccs.borderTopLeftRadius) || 0) < 4) {
                            candidate.style.setProperty("border-radius", "16px", "important");
                        }
                    }
                }
            }
        };

        const runPass = () => {
            if (!document.getElementById(id)) apply();
            if (!isChild) {
                ensureWallpaperLayer();
                syncBrowserHoles();
            }
            killFades();
            if (!isChild) cleanSplitAndAncestors();
            cleanSegmentedSwitches();
            cleanActionOverlays();
            markComposerBoxes();
            cleanPanelsCardsAndButtons();
        };

        apply();
        runPass();

        if (!window.__agyWallpaperObserverInstalled) {
            window.__agyWallpaperObserverInstalled = true;
            let timer = 0;
            let raf = 0;
            let holeRaf = 0;
            let lastRunAt = 0;
            const scheduleHoleSync = () => {
                if (isChild || holeRaf) return;
                holeRaf = requestAnimationFrame(() => {
                    holeRaf = 0;
                    syncBrowserHoles();
                });
            };
            const schedule = () => {
                if (timer || raf) return;
                const wait = Math.max(0, 50 - (Date.now() - lastRunAt));
                if (wait === 0) {
                    raf = requestAnimationFrame(() => {
                        raf = 0;
                        lastRunAt = Date.now();
                        runPass();
                    });
                } else {
                    timer = setTimeout(() => {
                        timer = 0;
                        raf = requestAnimationFrame(() => {
                            raf = 0;
                            lastRunAt = Date.now();
                            runPass();
                        });
                    }, wait);
                }
            };

            const cleanShallowNode = (el) => {
                if (!el || el.nodeType !== 1 || el === document.body || el === document.documentElement || el.id === bgId || el.id === id) return;
                if (isProtectedOverlay(el) || el.matches('[data-browser-hole]') || el.closest('[data-browser-hole]')) return;
                if (el.matches(PANEL_NODE_SEL)) {
                    cleanPanelElement(el);
                } else if (el.matches('span, a, i')) {
                    const cs = getComputedStyle(el);
                    if (cs.backgroundImage && cs.backgroundImage.includes("linear-gradient(") && isDarkNeutralGradient(cs.backgroundImage)) {
                        markNoFade(el);
                    }
                }
                if (el.matches(BUTTON_NODE_SEL)) {
                    cleanButtonElement(el);
                }
            };

            const observer = new MutationObserver((records) => {
                let relevant = false;
                const syncRoots = new Set();
                const syncAttrs = new Set();
                for (const rec of records) {
                    const t = rec.target;
                    if (t && (t.id === bgId || t.id === videoId || t.id === id)) continue;
                    if (rec.type === "attributes" && rec.attributeName && rec.attributeName.startsWith("data-agy-wp-")) continue;
                    relevant = true;
                    if (rec.type === "childList" && rec.addedNodes) {
                        if (t && t.nodeType === 1) syncAttrs.add(t);
                        for (const n of rec.addedNodes) {
                            if (n && n.nodeType === 1) syncRoots.add(n);
                        }
                    } else if (rec.type === "attributes" && t && t.nodeType === 1) {
                        syncAttrs.add(t);
                    }
                }
                if (!relevant) return;
                const budget = { left: 400 };
                // Pass 1: clean every added root itself first so no large tree can starve sibling panels/bars.
                for (const root of syncRoots) {
                    if (budget.left <= 0) break;
                    budget.left--;
                    cleanShallowNode(root);
                }
                for (const el of syncAttrs) {
                    if (budget.left <= 0) break;
                    budget.left--;
                    cleanShallowNode(el);
                }
                // Pass 2: clean direct children of every root (fair cap per root so a 500-row list cannot starve Overview).
                const rootsArr = Array.from(syncRoots);
                const perRootDirect = Math.max(8, Math.floor(Math.min(budget.left, 160) / Math.max(1, rootsArr.length)));
                for (const root of rootsArr) {
                    if (budget.left <= 0) break;
                    if (root.children) {
                        let taken = 0;
                        for (const ch of root.children) {
                            if (budget.left <= 0 || taken >= perRootDirect) break;
                            budget.left--;
                            taken++;
                            cleanShallowNode(ch);
                        }
                    }
                }
                // Pass 3: fair-share deep cleanup inside each added root within remaining sync budget.
                for (let i = 0; i < rootsArr.length && budget.left > 0; i++) {
                    const share = Math.max(16, Math.ceil(budget.left / (rootsArr.length - i)));
                    const subBudget = { left: Math.min(budget.left, share) };
                    const before = subBudget.left;
                    cleanSubtreeSync(rootsArr[i], subBudget);
                    budget.left -= (before - subBudget.left);
                }
                if (!isChild) scheduleHoleSync();
                schedule();
            });
            observer.observe(document.documentElement, {
                childList: true,
                subtree: true,
                attributes: true
            });

            if (!isChild) {
                if (typeof ResizeObserver === "function") {
                    holeResizeObserver = new ResizeObserver(scheduleHoleSync);
                    try { holeResizeObserver.observe(document.documentElement); } catch {}
                    syncBrowserHoles();
                }
                if (typeof window.addEventListener === "function") {
                    window.addEventListener("resize", () => {
                        scheduleHoleSync();
                        schedule();
                    }, { passive: true });
                }
                document.addEventListener("scroll", schedule, { passive: true, capture: true });
                document.addEventListener("pointermove", (event) => {
                    if (event.buttons && document.querySelector(ACTIVE_HOLE_SEL)) {
                        scheduleHoleSync();
                    }
                }, { passive: true, capture: true });
                document.addEventListener("transitionstart", () => {
                    if (!document.querySelector(ACTIVE_HOLE_SEL)) return;
                    const endAt = Date.now() + 350;
                    const tick = () => {
                        syncBrowserHoles();
                        if (Date.now() < endAt) requestAnimationFrame(tick);
                    };
                    requestAnimationFrame(tick);
                }, { passive: true, capture: true });
            }

            let lastHoveredRow = null;
            let hoverRaf = 0;
            const cleanHoveredRow = (row) => {
                if (!row || !row.isConnected || isProtectedOverlay(row)) return;
                killFadesIn(row);
                cleanActionOverlaysIn(row);
                if (
                    !row.dataset.agyWpBtn &&
                    !row.dataset.agyWpActionBtn &&
                    !row.dataset.agyWpTabActive &&
                    !row.dataset.agyWpNofade &&
                    !row.matches('[data-browser-hole]')
                ) {
                    const rCs = getComputedStyle(row);
                    const rCls = typeof row.className === "string" ? row.className : "";
                    const isInteractiveRow =
                        row.matches('li, a, button, [role="button"], [role="listitem"], [role="treeitem"]') ||
                        /\\bgroup\\b/.test(rCls);
                    if (rCs.position !== "fixed" && isNeutralDarkBg(rCs.backgroundColor)) {
                        if (isInteractiveRow) {
                            row.dataset.agyWpBtn = "1";
                        } else {
                            row.dataset.agyWpBubble = "1";
                        }
                    }
                }
            };
            document.addEventListener("pointerover", (event) => {
                const target = event.target && event.target.nodeType === 1 ? event.target : null;
                if (!target || isProtectedOverlay(target) || target.closest('[data-browser-hole]')) return;
                if (!isChild && !target.closest('#root')) return;
                let row = target;
                let fallback = target;
                let depth = 0;
                while (
                    row &&
                    depth < 6 &&
                    row !== document.body &&
                    row !== document.documentElement &&
                    !row.matches('#root, .bg-sidebar, aside, nav, main, [data-testid="conversation-view"]')
                ) {
                    fallback = row;
                    const cls = typeof row.className === "string" ? row.className : "";
                    if (row.matches('li, [role="listitem"], [role="treeitem"]') || /\\bgroup\\b/.test(cls)) {
                        break;
                    }
                    row = row.parentElement;
                    depth++;
                }
                const scoped = (row && row !== document.body && !row.matches('#root, .bg-sidebar, aside, nav, main, [data-testid="conversation-view"]'))
                    ? row
                    : fallback;
                if (!scoped || scoped === lastHoveredRow) return;
                lastHoveredRow = scoped;
                cleanHoveredRow(scoped);
                if (!hoverRaf) {
                    hoverRaf = requestAnimationFrame(() => {
                        hoverRaf = 0;
                        if (lastHoveredRow) cleanHoveredRow(lastHoveredRow);
                    });
                }
            }, { passive: true, capture: true });
        }
    })()`;
}

function isInternalPluginFrame(url) {
    if (!url || typeof url !== "string") return false;
    return (
        url === "about:blank" ||
        url.startsWith("about:srcdoc") ||
        url.startsWith("http://127.0.0.1") ||
        url.startsWith("http://localhost") ||
        url.startsWith("https://127.0.0.1") ||
        url.startsWith("https://localhost") ||
        url.startsWith("file://") ||
        url.startsWith("app://") ||
        url.startsWith("agy") ||
        url.startsWith("vscode-")
    );
}

function injectChildFrames(hubContents) {
    try {
        const mainFrame = hubContents.mainFrame;
        if (!mainFrame || !Array.isArray(mainFrame.framesInSubtree)) return;
        const childScript = buildCleanerScript(buildChildFrameCSS(), true);
        for (const frame of mainFrame.framesInSubtree) {
            if (!frame || frame === mainFrame) continue;
            if (!isInternalPluginFrame(frame.url)) continue;
            void frame.executeJavaScript(childScript, true).catch(() => {});
        }
    } catch {}
}

/** Injects the wallpaper <style>, video/image layer, strips dark panels/bubbles/outputs/toggles/Swarm cards & child iframes, and keeps them live. */
async function injectStyle(hubContents, attempt = 0) {
    try {
        const media = getMedia();
        const videoUrl = media.isVideo ? await ensureVideoServerUrl() : "";
        const script = buildCleanerScript(buildMainCSS(media), false, videoUrl);
        await hubContents.executeJavaScript(script, true);
        if (attempt > 0) log(`injected after retry ${attempt}`);
        injectChildFrames(hubContents);
    } catch (error) {
        log(`inject attempt ${attempt} failed: ${error.message}`);
        if (attempt < 5 && !hubContents.isDestroyed()) {
            setTimeout(() => {
                if (!hubContents.isDestroyed()) void injectStyle(hubContents, attempt + 1);
            }, 2000);
        }
    }
}

function attach(hubContents) {
    log(`attach wc=${hubContents?.id}`);
    hubContents.on("console-message", (...args) => {
        const event = args[0];
        const message = (event && typeof event === "object" && event.message) || args[2] || "";
        if (typeof message === "string" && message.includes("AGYDIAG")) {
            log(`page ${message.replace("AGYDIAG ", "")}`);
        }
    });
    hubContents.on("did-finish-load", () => {
        if (hubContents.isDestroyed()) return;
        try {
            injectStyle(hubContents);
        } catch (error) {
            log(`could not inject wallpaper: ${error.message}`);
        }
    });
    hubContents.on("did-frame-finish-load", (_event, isMainFrame) => {
        if (hubContents.isDestroyed() || isMainFrame) return;
        injectChildFrames(hubContents);
    });
}

module.exports = { attach };
