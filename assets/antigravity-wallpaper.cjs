"use strict";

const fs = require("node:fs");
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

let bgDataUrl;
function getBgDataUrl() {
    if (bgDataUrl === undefined) {
        const buf = fs.readFileSync(path.join(__dirname, "bg.gif"));
        let mime = "image/gif";
        if (buf.length >= 8 && buf[0] === 0x89 && buf[1] === 0x50 && buf[2] === 0x4e && buf[3] === 0x47) {
            mime = "image/png";
        } else if (buf.length >= 3 && buf[0] === 0xff && buf[1] === 0xd8 && buf[2] === 0xff) {
            mime = "image/jpeg";
        } else if (buf.length >= 12 && buf.toString("ascii", 0, 4) === "RIFF" && buf.toString("ascii", 8, 12) === "WEBP") {
            mime = "image/webp";
        } else if (buf.length >= 2 && buf[0] === 0x42 && buf[1] === 0x4d) {
            mime = "image/bmp";
        }
        bgDataUrl = `data:${mime};base64,${buf.toString("base64")}`;
    }
    return bgDataUrl;
}

function readConfig() {
    try {
        return JSON.parse(fs.readFileSync(CONFIG, "utf8")) || {};
    } catch {
        return {};
    }
}

function buildCSS() {
    const config = readConfig();
    const dim = Math.min(0.92, Math.max(0, Number.isFinite(config.dim) ? config.dim : 0.6));
    const mode = ["stretch", "contain", "center"].includes(config.mode) ? config.mode : "stretch";
    const size = mode === "stretch" ? "100% 100%" : mode === "contain" ? "contain" : "auto";
    const bgUrl = getBgDataUrl();
    return `
        html, body {
            background-image: linear-gradient(rgba(19, 19, 19, ${dim.toFixed(3)}), rgba(19, 19, 19, ${dim.toFixed(3)})), url("${bgUrl}") !important;
            background-size: ${size} !important;
            background-position: center !important;
            background-repeat: no-repeat !important;
            background-attachment: fixed !important;
            background-color: #131313 !important;
        }
        #root, .agy-shell, .agy-inset-shell, .agy-sheet, .browser-hole-ancestor,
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
        }
        .surface-composer, .surface-composer-card {
            background-color: transparent !important;
            background-image: none !important;
            box-shadow: none !important;
            backdrop-filter: none !important;
            -webkit-backdrop-filter: none !important;
        }
        [class*="from-card"],
        [class*="from-background"],
        [class*="to-background"],
        [class*="via-background"],
        [class*="from-black"],
        [class*="to-black"],
        [class*="via-black"],
        [class*="from-zinc-9"],
        [class*="from-neutral-9"] {
            background-image: none !important;
        }
        [data-testid="queued-messages-card"] {
            background-color: transparent !important;
            box-shadow: none !important;
        }
        [data-testid="queued-messages-card"] [class*="bg-secondary"],
        [data-testid="queued-messages-card"] [class*="bg-muted"],
        [data-testid="queued-messages-card"] [class*="bg-card"] {
            background-color: transparent !important;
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
    `;
}

/** Injects the wallpaper <style>, strips dark panels/bubbles/outputs/toggles/fades, and keeps them live across DOM updates. */
function injectStyle(hubContents, attempt = 0) {
    const script = `(() => {
        const css = ${JSON.stringify(buildCSS())};
        const id = "agy-local-wallpaper-style";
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

        const parseAlpha = (raw) => {
            if (raw === undefined || raw === null || raw === "") return 1;
            const s = String(raw).trim();
            if (s.endsWith("%")) return parseFloat(s) / 100;
            const n = parseFloat(s);
            return Number.isFinite(n) ? n : 1;
        };

        const parseRgbBrightness = (bg) => {
            if (!bg || bg === "transparent" || bg === "none") return null;
            let m = bg.match(/^rgba?\\(\\s*([\\d.]+)[,\\s]+([\\d.]+)[,\\s]+([\\d.]+)(?:\\s*[,/]\\s*([\\d.%]+))?\\s*\\)$/i);
            if (m) {
                const r = parseFloat(m[1]), g = parseFloat(m[2]), b = parseFloat(m[3]);
                const a = parseAlpha(m[4]);
                const max = Math.max(r, g, b), min = Math.min(r, g, b);
                return { a, level: max / 255, spread: (max - min) / 255 };
            }
            m = bg.match(/^color\\(\\s*srgb\\s+([\\d.]+)\\s+([\\d.]+)\\s+([\\d.]+)(?:\\s*\\/\\s*([\\d.%]+))?\\s*\\)$/i);
            if (m) {
                const r = parseFloat(m[1]), g = parseFloat(m[2]), b = parseFloat(m[3]);
                const a = parseAlpha(m[4]);
                const max = Math.max(r, g, b), min = Math.min(r, g, b);
                return { a, level: max, spread: max - min };
            }
            m = bg.match(/^oklch\\(\\s*([\\d.%]+)\\s+([\\d.]+)\\s+[\\d.a-z]+(?:\\s*\\/\\s*([\\d.%]+))?\\s*\\)$/i);
            if (m) {
                const l = m[1].endsWith("%") ? parseFloat(m[1]) / 100 : parseFloat(m[1]);
                const c = parseFloat(m[2]);
                const a = parseAlpha(m[3]);
                return { a, level: l * 0.75, spread: c * 2 };
            }
            m = bg.match(/^oklab\\(\\s*([\\d.%]+)\\s+([-\\d.]+)\\s+([-\\d.]+)(?:\\s*\\/\\s*([\\d.%]+))?\\s*\\)$/i);
            if (m) {
                const l = m[1].endsWith("%") ? parseFloat(m[1]) / 100 : parseFloat(m[1]);
                const ca = Math.abs(parseFloat(m[2])), cb = Math.abs(parseFloat(m[3]));
                const a = parseAlpha(m[4]);
                return { a, level: l * 0.75, spread: Math.max(ca, cb) * 2.5 };
            }
            return null;
        };

        const isNeutralDarkBg = (bg) => {
            const parsed = parseRgbBrightness(bg);
            if (!parsed) return false;
            return parsed.a > 0.12 && parsed.level <= 0.30 && parsed.spread <= 0.10;
        };

        const isProtectedOverlay = (el) => {
            if (!el || el.nodeType !== 1) return true;
            return Boolean(el.closest(OVERLAY_SEL));
        };

        const markSurface = (el) => {
            if (!el || el === document.body || el === document.documentElement) return;
            if (isProtectedOverlay(el)) return;
            if (el.dataset.agyWpSurface !== "1") {
                el.dataset.agyWpSurface = "1";
            }
        };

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

        const killFades = () => {
            for (const el of document.querySelectorAll('div[style*="linear-gradient"], span[style*="linear-gradient"]')) {
                if (isProtectedOverlay(el)) continue;
                const bg = el.style.background || el.style.backgroundImage || "";
                if (
                    bg.includes("linear-gradient") &&
                    (bg.includes("var(--background)") || bg.includes("0, 0, 0") || bg.includes("#000") || bg.includes("black") || bg.includes("19, 19"))
                ) {
                    el.style.setProperty("background", "transparent", "important");
                    el.style.setProperty("background-image", "none", "important");
                }
            }
            for (const el of document.querySelectorAll('[data-testid="conversation-view"] div, [data-testid="conversation-view"] span')) {
                if (isProtectedOverlay(el)) continue;
                const cs = getComputedStyle(el);
                if (!cs.backgroundImage || !cs.backgroundImage.startsWith("linear-gradient(")) continue;
                if (cs.pointerEvents === "none" || cs.position === "absolute" || cs.position === "sticky") {
                    el.style.setProperty("background-image", "none", "important");
                    el.style.setProperty("background-color", "transparent", "important");
                }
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
                                if (
                                    sib.matches('button, input, textarea, select, [data-browser-hole]') ||
                                    sib.querySelector('[data-browser-hole]')
                                ) {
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

        const cleanSidebarButtons = () => {
            const sidebarBtns = document.querySelectorAll(
                '.bg-sidebar button, .bg-sidebar a, .bg-sidebar [role="button"], ' +
                'aside button, aside [role="button"], ' +
                '[data-sidebar] button, [data-testid*="sidebar"] button, ' +
                'button[data-testid*="new-conversation"], button[data-testid*="new-chat"]'
            );
            for (const btn of sidebarBtns) {
                if (btn.dataset.agyWpBtn === "1" || isProtectedOverlay(btn)) continue;
                const text = (btn.textContent || "").trim();
                const aria = (btn.getAttribute("aria-label") || "").trim();
                const isNewConv = /new\\s+conversation/i.test(text) || /new\\s+conversation/i.test(aria);
                const cs = getComputedStyle(btn);
                if (isNewConv || isNeutralDarkBg(cs.backgroundColor)) {
                    btn.dataset.agyWpBtn = "1";
                }
            }
            for (const btn of document.querySelectorAll('button, [role="button"]')) {
                if (btn.dataset.agyWpBtn === "1" || isProtectedOverlay(btn)) continue;
                const text = (btn.textContent || "").trim();
                const aria = (btn.getAttribute("aria-label") || "").trim();
                if (/^\\+?\\s*new\\s+conversation$/i.test(text) || /new\\s+conversation/i.test(aria)) {
                    btn.dataset.agyWpBtn = "1";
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

        const cleanPanelsAndCards = () => {
            const containers = document.querySelectorAll(
                '[data-testid="conversation-view"], ' +
                '[data-main-content], [data-main-content-body], ' +
                '[data-side-panel], [data-side-panel-body], [data-side-panel-strip], ' +
                '[data-tiling-pane], [data-pane-id], .agy-sheet, .agy-inset-shell, .agy-home'
            );
            for (const container of containers) {
                if (container.matches('[data-browser-hole]') || container.closest('[data-browser-hole]')) continue;
                const nodes = container.querySelectorAll('div, section, article, aside, nav, pre, header, footer');
                for (const el of nodes) {
                    if (el.dataset.agyWpBubble === "1" || el.dataset.agyWpSurface === "1" || el.dataset.agyWpPre === "1") continue;
                    if (
                        el.matches(SKIP_CHAT_SEL) ||
                        el.matches('[data-browser-hole]') ||
                        el.closest('[data-browser-hole], button, ' + OVERLAY_SEL)
                    ) {
                        continue;
                    }
                    const cs = getComputedStyle(el);
                    if (cs.position === "fixed") continue;
                    if (el.tagName === "PRE") {
                        el.dataset.agyWpPre = "1";
                        continue;
                    }
                    if (isNeutralDarkBg(cs.backgroundColor)) {
                        el.dataset.agyWpBubble = "1";
                    }
                }
            }
            // Also make neutral dark row buttons inside side-panel cards (Overview / Subagents / Tasks) transparent
            const panelBtns = document.querySelectorAll(
                '[data-side-panel] button, [data-side-panel-body] button, [data-side-panel-strip] button, ' +
                '[data-side-panel] [role="button"], [data-side-panel-strip] [role="button"]'
            );
            for (const btn of panelBtns) {
                if (btn.dataset.agyWpBtn === "1" || btn.dataset.agyWpTabActive === "1" || isProtectedOverlay(btn)) continue;
                if (btn.closest('[data-browser-hole]')) continue;
                const cs = getComputedStyle(btn);
                if (cs.position === "fixed") continue;
                if (isNeutralDarkBg(cs.backgroundColor)) {
                    btn.dataset.agyWpBtn = "1";
                }
            }
        };

        const runPass = () => {
            if (!document.getElementById(id)) apply();
            killFades();
            cleanSplitAndAncestors();
            cleanSidebarButtons();
            cleanSegmentedSwitches();
            cleanPanelsAndCards();
        };

        apply();
        runPass();

        let timer = 0;
        let raf = 0;
        const schedule = () => {
            if (timer || raf) return;
            timer = setTimeout(() => {
                timer = 0;
                raf = requestAnimationFrame(() => {
                    raf = 0;
                    runPass();
                });
            }, 60);
        };

        const observer = new MutationObserver(schedule);
        observer.observe(document.documentElement, {
            childList: true,
            subtree: true,
            attributes: true,
            attributeFilter: ["class", "style", "data-browser-hole", "aria-selected", "data-state"]
        });
    })()`;
    void hubContents.executeJavaScript(script, true).then(() => {
        if (attempt > 0) log(`injected after retry ${attempt}`);
    }).catch((error) => {
        log(`inject attempt ${attempt} failed: ${error.message}`);
        if (attempt < 5 && !hubContents.isDestroyed()) {
            setTimeout(() => {
                if (!hubContents.isDestroyed()) injectStyle(hubContents, attempt + 1);
            }, 2000);
        }
    });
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
}

module.exports = { attach };
