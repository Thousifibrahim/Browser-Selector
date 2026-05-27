const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;

const appWindow = getCurrentWindow();
const PRIMARY_BROWSER_ORDER = ["chrome", "brave", "firefox", "edge"];
const SUPPORTED_PROTOCOLS = new Set(["http:", "https:", "file:", "ftp:"]);

let browsers = [];
let config = {};
let targetUrl = "";
let focused = 0;
let settingsOpen = false;
let privateMode = false;
let launching = false;
let settingsTab = "core";

const element = (id) => document.getElementById(id);

function normalizeBrowserKey(value) {
  const compact = String(value || "")
    .toLowerCase()
    .replace(/[\s_-]/g, "");

  if (compact.includes("msedge") || compact.includes("microsoftedge") || compact === "edge") return "edge";
  if (compact.includes("chrome") && !compact.includes("chromium")) return "chrome";
  if (compact.includes("brave")) return "brave";
  if (compact.includes("firefox")) return "firefox";
  if (compact.includes("opera") || compact.includes("operagx")) return "opera";
  if (compact.includes("vivaldi")) return "vivaldi";
  if (compact.includes("arc")) return "arc";
  if (compact.includes("zen") || compact.includes("zenbrowser")) return "zen";
  return compact || "generic";
}

function browserKey(browser) {
  return normalizeBrowserKey(`${browser.icon_name || ""} ${browser.id || ""} ${browser.name || ""}`);
}

function sortPrimaryBrowsers(detected) {
  const byKey = new Map();

  for (const browser of detected) {
    const key = browserKey(browser);
    if (PRIMARY_BROWSER_ORDER.includes(key) && !byKey.has(key)) {
      byKey.set(key, browser);
    }
  }

  const primary = PRIMARY_BROWSER_ORDER.map((key) => byKey.get(key)).filter(Boolean);
  return primary.length ? primary : detected.slice(0, 4);
}

function browserIcon(browser) {
  const key = browserKey(browser);
  const icons = {
    chrome: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <circle cx="24" cy="24" r="20" fill="#F4B400"/>
        <path d="M24 4a20 20 0 0 1 17.3 10H24Z" fill="#EA4335"/>
        <path d="M41.3 14A20 20 0 0 1 24 44l8.5-14.7Z" fill="#34A853"/>
        <path d="M24 44A20 20 0 0 1 6.7 14L15.3 29Z" fill="#FBBC05"/>
        <circle cx="24" cy="24" r="8" fill="#4285F4"/>
        <circle cx="24" cy="24" r="10" fill="none" stroke="#fff" stroke-width="3"/>
      </svg>`,
    brave: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <path d="M24 4 42 12l-2.5 22L24 44 8.5 34 6 12Z" fill="#FB542B"/>
        <path d="M14 16h20l3 7-5 12-8 5-8-5-5-12Z" fill="#FF7654"/>
        <path d="M24 24v12l-6-4-3-8h6Zm0 0v12l6-4 3-8h-6Z" fill="#FFF" opacity="0.7"/>
      </svg>`,
    firefox: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <circle cx="24" cy="25" r="19" fill="#3023AE"/>
        <path d="M36 12c4 4 7 10 7 15 0 11-8 19-19 19-8 0-15-5-18-12 6 3 11 1 14-3-6-1-10-5-10-11 4 2 7 2 10 0-1-3-1-8 3-12 2 5 7 7 13 4Z" fill="#FF980E"/>
        <path d="M38 22c1 10-6 18-15 18-6 0-11-3-14-8 7 3 13 1 17-5s7-6 12-5Z" fill="#FFBD4F"/>
      </svg>`,
    edge: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <path d="M42 28c0 10-8 18-18 18C13 46 4 38 4 27c0-12 9-22 21-24 10 1 17 10 17 19Z" fill="#0078D4"/>
        <path d="M8 31c5-10 14-13 24-9 7 3 10 8 10 14-3 7-10 10-18 10-9 0-15-5-16-15Z" fill="#50E6FF"/>
        <path d="M10 29c4-5 10-7 16-7 8 0 14 5 15 11-5-4-12-3-18 0-6 2-10 1-13-4Z" fill="#fff" opacity="0.7"/>
      </svg>`,
    opera: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <circle cx="24" cy="24" r="20" fill="#FF1B2D"/>
        <ellipse cx="24" cy="24" rx="10" ry="16" fill="#B6001A"/>
        <ellipse cx="24" cy="24" rx="7" ry="13" fill="#FF1B2D"/>
        <ellipse cx="24" cy="24" rx="4.5" ry="10" fill="#fff" opacity="0.85"/>
      </svg>`,
    vivaldi: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <circle cx="24" cy="24" r="20" fill="#EF3939"/>
        <path d="M18 14h2l10 18h-3L18 14ZM30 14h-2L18 32h3l9-18Z" fill="#fff"/>
      </svg>`,
    arc: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <defs><linearGradient id="arcG" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FF6B8A"/><stop offset="0.5" stop-color="#B36BFF"/><stop offset="1" stop-color="#6B9FFF"/></linearGradient></defs>
        <rect x="6" y="6" width="36" height="36" rx="10" fill="url(#arcG)"/>
        <path d="M15 14c0 0 3 16 9 16s9-16 9-16" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/>
      </svg>`,
    zen: `
      <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
        <circle cx="24" cy="24" r="20" fill="#6366F1"/>
        <circle cx="24" cy="24" r="13" fill="none" stroke="#fff" stroke-width="2.5"/>
        <circle cx="24" cy="24" r="5" fill="#fff"/>
      </svg>`
  };

  return icons[key] || `
    <svg class="tile-icon" viewBox="0 0 48 48" aria-hidden="true">
      <rect x="6" y="6" width="36" height="36" rx="10" fill="#64748B"/>
      <circle cx="24" cy="24" r="10" fill="#E2E8F0"/>
    </svg>`;
}

function isSupportedUrl(value) {
  try {
    return SUPPORTED_PROTOCOLS.has(new URL(value).protocol);
  } catch {
    return false;
  }
}

function normalizeEditedUrl(value) {
  const trimmed = value.trim();
  if (!trimmed) return "";
  if (isSupportedUrl(trimmed)) return trimmed;

  if (!trimmed.includes("://") && /[\w-]+\.[\w.-]+/.test(trimmed)) {
    const withScheme = `https://${trimmed}`;
    if (isSupportedUrl(withScheme)) return withScheme;
  }

  return "";
}

function displayUrl() {
  if (!targetUrl) return "";
  if (config.mask_urls === false) return targetUrl;

  try {
    const parsed = new URL(targetUrl);
    return `${parsed.protocol}//${parsed.host}${parsed.pathname && parsed.pathname !== "/" ? "/..." : ""}`;
  } catch {
    return targetUrl;
  }
}

function setUrlPreview() {
  const hostText = element("hostText");
  const urlEditor = element("urlEditor");
  const editorFocused = document.activeElement === urlEditor;

  if (!targetUrl) {
    hostText.textContent = "Ready";
    if (!editorFocused) urlEditor.value = "";
    urlEditor.removeAttribute("title");
    return;
  }

  urlEditor.title = targetUrl;
  if (!editorFocused) urlEditor.value = displayUrl();

  try {
    const parsed = new URL(targetUrl);
    hostText.textContent = parsed.hostname || "Local file";
  } catch {
    hostText.textContent = "Incoming link";
  }
}

function commitUrlEditor() {
  const urlEditor = element("urlEditor");
  const typed = urlEditor.value.trim();
  const normalized = normalizeEditedUrl(typed);

  if (!typed) {
    targetUrl = "";
    urlEditor.classList.remove("invalid");
    setUrlPreview();
    return true;
  }

  if (!normalized) {
    urlEditor.classList.add("invalid");
    setTimeout(() => urlEditor.classList.remove("invalid"), 900);
    setUrlPreview();
    return false;
  }

  targetUrl = normalized;
  urlEditor.classList.remove("invalid");
  setUrlPreview();
  seedRulePattern();
  return true;
}

function targetHost() {
  if (!targetUrl) return "";

  try {
    return new URL(targetUrl).hostname.toLowerCase();
  } catch {
    return "";
  }
}

function ensureConfigDefaults() {
  if (!Array.isArray(config.rules)) config.rules = [];
  if (typeof config.mask_urls !== "boolean") config.mask_urls = true;
  if (typeof config.encrypt_config !== "boolean") config.encrypt_config = true;
}

function applyTheme() {
  const theme = config.theme || "system";
  document.documentElement.dataset.theme = theme;
  element("themeSelect").value = theme;
}

async function saveConfig() {
  ensureConfigDefaults();
  await invoke("save_config", { newConfig: config });
}

async function rememberDomainForBrowser(browserId) {
  if (config.remember_per_domain !== true || !targetUrl) return;

  const host = targetHost();
  if (!host) return;

  upsertRule(host, browserId);
  config.last_used_browser = browserId;
  await saveConfig();
}

function browserLabel(browserId) {
  const normalized = normalizeBrowserKey(browserId);
  const browser = browsers.find((candidate) => browserKey(candidate) === normalized || candidate.id === browserId);
  return browser?.name || browserId;
}

function renderBrowsers() {
  const grid = element("browserGrid");
  grid.innerHTML = "";
  element("emptyState").hidden = browsers.length > 0;

  // Dynamic tile sizing: fewer browsers = bigger tiles
  const count = browsers.length;
  const minSize = count <= 3 ? "120px" : count <= 5 ? "100px" : "90px";
  grid.style.gridTemplateColumns = `repeat(auto-fill, minmax(${minSize}, 1fr))`;

  browsers.forEach((browser, index) => {
    const tile = document.createElement("button");
    tile.className = `browser-card browser-${browserKey(browser)}`;
    tile.type = "button";
    tile.title = browser.name;
    tile.setAttribute("role", "option");
    tile.setAttribute("aria-label", `Open ${browser.name}`);

    const label = document.createElement("span");
    label.className = "browser-label";
    label.textContent = browser.name;

    tile.innerHTML = browserIcon(browser);
    tile.appendChild(label);
    tile.addEventListener("mouseenter", () => setFocused(index));
    tile.addEventListener("focus", () => setFocused(index));
    tile.addEventListener("click", () => openBrowser(browser.id));
    grid.appendChild(tile);
  });

  setFocused(Math.min(focused, Math.max(0, browsers.length - 1)));
  renderBrowserOptions();
  renderRules();
}

function setFocused(index) {
  focused = index;
  document.querySelectorAll(".browser-card").forEach((card, cardIndex) => {
    const active = cardIndex === focused;
    card.classList.toggle("active", active);
    card.setAttribute("aria-selected", String(active));
  });
}

function selectedBrowser() {
  return browsers[Math.max(0, Math.min(focused, browsers.length - 1))];
}

function setPrivateMode(enabled) {
  privateMode = enabled;
  document.body.classList.toggle("private-mode", privateMode);
  element("privacyTile").classList.toggle("active", privateMode);
  element("privacyTile").setAttribute("aria-pressed", String(privateMode));
}

function setSettingsTab(tab) {
  settingsTab = tab;
  document.querySelectorAll(".settings-tab").forEach((button) => {
    button.classList.toggle("active", button.dataset.settingsTab === settingsTab);
  });

  element("settingsCore").hidden = settingsTab !== "core";
  element("settingsRules").hidden = settingsTab !== "rules";
  element("settingsPrivacy").hidden = settingsTab !== "privacy";
}

function toggleSettings(force, tab = settingsTab) {
  settingsOpen = force ?? !settingsOpen;
  element("settingsPanel").hidden = !settingsOpen;
  element("launcherView").classList.toggle("dimmed", settingsOpen);
  if (settingsOpen) {
    setSettingsTab(tab);
    seedRulePattern();
  }
}

async function closeWindow() {
  const shell = element("shell");
  shell.classList.remove("shell-enter");
  shell.classList.add("shell-exit");
  await new Promise((resolve) => setTimeout(resolve, 80));
  if (typeof appWindow.destroy === "function") {
    await appWindow.destroy();
    return;
  }
  await appWindow.close();
}

async function openBrowser(browserId) {
  if (launching) return;

  if (document.activeElement === element("urlEditor") && !commitUrlEditor()) return;

  launching = true;
  document.body.classList.add("launching");

  try {
    if (targetUrl) {
      const command = privateMode ? "open_in_browser_private" : "open_in_browser";
      await invoke(command, { browserId, url: targetUrl });
      if (!privateMode) await rememberDomainForBrowser(browserId);
    } else {
      const command = privateMode ? "open_browser_home_private" : "open_browser_home";
      await invoke(command, { browserId });
    }

    await closeWindow();
  } catch (error) {
    launching = false;
    document.body.classList.remove("launching");
    console.error("Portway launch failed", error);
  }
}

async function copyUrl() {
  if (!targetUrl) return;

  try {
    await navigator.clipboard.writeText(targetUrl);
    element("copyUrlBtn").classList.add("copied");
    setTimeout(() => element("copyUrlBtn").classList.remove("copied"), 900);
  } catch (error) {
    console.error("Copy failed", error);
  }
}

function syncSettings() {
  ensureConfigDefaults();
  element("alwaysAsk").checked = !(config.remember_per_domain === true);
  element("rememberDomain").checked = config.remember_per_domain === true;
  element("maskUrls").checked = config.mask_urls === true;
  element("encryptConfig").checked = config.encrypt_config === true;
  applyTheme();
  renderBrowserOptions();
  renderRules();
}

function renderBrowserOptions() {
  const select = element("ruleBrowserSelect");
  if (!select) return;

  select.innerHTML = "";
  for (const browser of browsers) {
    const option = document.createElement("option");
    option.value = browser.id;
    option.textContent = browser.name;
    select.appendChild(option);
  }
  select.disabled = browsers.length === 0;
}

function normalizeRulePattern(value) {
  const trimmed = value.trim().toLowerCase();
  if (!trimmed) return "";

  if (trimmed.startsWith("*.")) {
    return `*.${trimmed.slice(2).split(/[/?#]/)[0]}`;
  }

  try {
    return new URL(trimmed.includes("://") ? trimmed : `https://${trimmed}`).hostname.toLowerCase();
  } catch {
    return trimmed.split(/[/?#]/)[0].replace(/^\.+/, "");
  }
}

function upsertRule(pattern, browserId) {
  const normalizedPattern = normalizeRulePattern(pattern);
  if (!normalizedPattern || !browserId) return false;

  const existing = config.rules.find((rule) => rule.pattern === normalizedPattern);
  if (existing) existing.browser_id = browserId;
  else config.rules.unshift({ pattern: normalizedPattern, browser_id: browserId });

  config.rules = config.rules.slice(0, 500);
  return true;
}

function seedRulePattern() {
  const input = element("rulePattern");
  if (!input || input.value.trim()) return;

  const host = targetHost();
  if (host) input.value = host;
}

async function saveRuleFromForm() {
  const patternInput = element("rulePattern");
  const browserSelect = element("ruleBrowserSelect");
  if (!upsertRule(patternInput.value, browserSelect.value)) {
    patternInput.classList.add("invalid");
    setTimeout(() => patternInput.classList.remove("invalid"), 900);
    return;
  }

  config.remember_per_domain = true;
  patternInput.value = "";
  syncSettings();
  await saveConfig();
}

async function removeRule(ruleIndex) {
  config.rules.splice(ruleIndex, 1);
  renderRules();
  await saveConfig();
}

function renderRules() {
  const list = element("rulesList");
  if (!list) return;

  list.innerHTML = "";
  if (!config.rules.length) {
    const empty = document.createElement("div");
    empty.className = "rule-empty";
    empty.textContent = "No URL rules";
    list.appendChild(empty);
    return;
  }

  config.rules.slice(0, 6).forEach((rule, index) => {
    const item = document.createElement("div");
    item.className = "rule-item";

    const pattern = document.createElement("span");
    pattern.textContent = rule.pattern;

    const browser = document.createElement("strong");
    browser.textContent = browserLabel(rule.browser_id);

    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "rule-remove";
    remove.title = "Remove rule";
    remove.setAttribute("aria-label", `Remove ${rule.pattern}`);
    remove.textContent = "x";
    remove.addEventListener("click", () => removeRule(index));

    item.append(pattern, browser, remove);
    list.appendChild(item);
  });
}

async function loadState() {
  const [detected, url, cfg] = await Promise.all([
    invoke("get_browsers"),
    invoke("get_target_url"),
    invoke("get_config")
  ]);

  browsers = sortPrimaryBrowsers(detected || []);
  targetUrl = url || "";
  config = cfg || {};
  ensureConfigDefaults();

  setUrlPreview();
  renderBrowsers();
  syncSettings();

  if (targetUrl && config.remember_per_domain === true && config.rules.length) {
    const match = await invoke("get_rule_match", { url: targetUrl });
    if (match) await openBrowser(match);
  }

  document.body.classList.add("ready");
}

function isInteractiveTarget(target) {
  return Boolean(target.closest("button, input, select, textarea, a, form, [role='button']"));
}

function bindWindowDrag() {
  document.querySelectorAll("[data-drag-region]").forEach((region) => {
    region.addEventListener("pointerdown", async (event) => {
      if (event.button !== 0 || isInteractiveTarget(event.target)) return;

      try {
        await appWindow.startDragging();
      } catch (error) {
        console.error("Window drag failed", error);
      }
    });

    region.addEventListener("dblclick", async (event) => {
      if (isInteractiveTarget(event.target)) return;

      try {
        await appWindow.toggleMaximize();
      } catch (error) {
        console.error("Window zoom failed", error);
      }
    });
  });
}

function droppedUrl(dataTransfer) {
  const uriList = dataTransfer.getData("text/uri-list");
  const uri = uriList
    .split(/\r?\n/)
    .map((line) => line.trim())
    .find((line) => line && !line.startsWith("#"));

  if (uri && isSupportedUrl(uri)) return uri;

  const text = dataTransfer.getData("text/plain").trim();
  if (text && isSupportedUrl(text)) return text;

  const href = dataTransfer.getData("text/html").match(/href=["']([^"']+)["']/i)?.[1];
  if (href && isSupportedUrl(href)) return href;

  return "";
}

function bindUrlDrop() {
  const shell = element("shell");

  window.addEventListener("dragover", (event) => {
    event.preventDefault();
    shell.classList.add("drop-active");
  });

  window.addEventListener("dragleave", (event) => {
    if (event.clientX <= 0 || event.clientY <= 0 || event.clientX >= window.innerWidth || event.clientY >= window.innerHeight) {
      shell.classList.remove("drop-active");
    }
  });

  window.addEventListener("drop", (event) => {
    event.preventDefault();
    shell.classList.remove("drop-active");

    const url = droppedUrl(event.dataTransfer);
    if (!url) return;

    targetUrl = url;
    setUrlPreview();
    seedRulePattern();
  });
}

function bindControls() {
  element("closeBtn").addEventListener("click", closeWindow);
  element("minimizeBtn").addEventListener("click", () => appWindow.minimize());
  element("zoomBtn").addEventListener("click", () => appWindow.toggleMaximize());
  element("copyUrlBtn").addEventListener("click", copyUrl);
  element("privacyTile").addEventListener("click", () => setPrivateMode(!privateMode));
  element("settingsTile").addEventListener("click", () => toggleSettings(true));
  element("closeSettingsBtn").addEventListener("click", () => toggleSettings(false));
  element("urlForm").addEventListener("submit", (event) => {
    event.preventDefault();
    commitUrlEditor();
    element("urlEditor").blur();
  });
  element("urlEditor").addEventListener("focus", () => {
    element("urlEditor").value = targetUrl;
  });
  element("urlEditor").addEventListener("blur", commitUrlEditor);

  document.querySelectorAll(".settings-tab").forEach((button) => {
    button.addEventListener("click", () => setSettingsTab(button.dataset.settingsTab));
  });

  element("alwaysAsk").addEventListener("change", async (event) => {
    config.remember_per_domain = !event.target.checked;
    element("rememberDomain").checked = config.remember_per_domain;
    await saveConfig();
  });

  element("rememberDomain").addEventListener("change", async (event) => {
    config.remember_per_domain = event.target.checked;
    element("alwaysAsk").checked = !config.remember_per_domain;
    await saveConfig();
  });

  element("maskUrls").addEventListener("change", async (event) => {
    config.mask_urls = event.target.checked;
    setUrlPreview();
    await saveConfig();
  });

  element("encryptConfig").addEventListener("change", async (event) => {
    config.encrypt_config = event.target.checked;
    await saveConfig();
  });

  element("themeSelect").addEventListener("change", async (event) => {
    config.theme = event.target.value;
    applyTheme();
    await saveConfig();
  });

  element("rescanBtn").addEventListener("click", async () => {
    browsers = sortPrimaryBrowsers(await invoke("refresh_browsers"));
    renderBrowsers();
  });

  element("setDefaultBtn").addEventListener("click", () => {
    if (window.__TAURI__.shell?.open) {
      window.__TAURI__.shell.open("ms-settings:defaultapps");
    }
  });

  element("saveRuleBtn").addEventListener("click", saveRuleFromForm);
  element("rulePattern").addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      saveRuleFromForm();
    }
  });

  document.addEventListener("keydown", async (event) => {
    if (event.key === "Escape") {
      if (settingsOpen) toggleSettings(false);
      else await closeWindow();
      return;
    }

    if (event.key === ",") {
      toggleSettings(true);
      return;
    }

    if (event.key.toLowerCase() === "p" && document.activeElement !== element("urlEditor")) {
      setPrivateMode(!privateMode);
      return;
    }

    if (settingsOpen || !browsers.length || document.activeElement === element("urlEditor")) return;

    const columns = Math.max(1, Math.min(4, browsers.length));
    if (event.key === "ArrowRight" || event.key === "Tab" && !event.shiftKey) {
      event.preventDefault();
      setFocused((focused + 1) % browsers.length);
      return;
    }
    if (event.key === "ArrowLeft" || event.key === "Tab" && event.shiftKey) {
      event.preventDefault();
      setFocused((focused - 1 + browsers.length) % browsers.length);
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setFocused(Math.min(focused + columns, browsers.length - 1));
      return;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      setFocused(Math.max(focused - columns, 0));
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      const browser = selectedBrowser();
      if (browser) await openBrowser(browser.id);
      return;
    }
    if (event.key.toLowerCase() === "c") {
      await copyUrl();
      return;
    }

    const numeric = Number.parseInt(event.key, 10);
    if (Number.isInteger(numeric) && numeric >= 1 && numeric <= browsers.length) {
      await openBrowser(browsers[numeric - 1].id);
    }
  });
}

document.addEventListener("DOMContentLoaded", async () => {
  bindControls();
  bindWindowDrag();
  bindUrlDrop();

  try {
    await loadState();
  } catch (error) {
    document.body.classList.add("ready");
    console.error("Portway initialization failed", error);
  }
});