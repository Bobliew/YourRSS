"use strict";

const $ = (id) => document.getElementById(id);
const pageSize = 30;
const statusNames = { pending: "待抓取", ok: "正常", empty: "暂无条目", error: "读取失败" };
const titles = { news: "新闻收件箱", sources: "订阅源目录", agents: "连接你的 Agent" };
const colors = {
  财经市场: "#4c8068",
  加密资产: "#b3783b",
  "科技与 AI": "#707bac",
  国际新闻: "#4e899d",
  体育: "#ad6760",
};
const beijing = "Asia/Shanghai";
const dayKey = new Intl.DateTimeFormat("en-CA", {
  timeZone: beijing,
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
});
const dayName = new Intl.DateTimeFormat("zh-CN", {
  timeZone: beijing,
  year: "numeric",
  month: "long",
  day: "numeric",
  weekday: "long",
});
const clock = new Intl.DateTimeFormat("zh-CN", {
  timeZone: beijing,
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});
const integer = new Intl.NumberFormat("zh-CN");
const state = {
  sources: [],
  byId: new Map(),
  excluded: [],
  status: null,
  route: readRoute(),
  rows: [],
  total: null,
  cursor: null,
  generation: 0,
  controller: null,
  busy: false,
  errors: new Map(),
  openSources: new Set(),
  expanded: new Set(),
  pollTimer: null,
  searchTimer: null,
  polling: false,
  posting: false,
  connected: false,
  metaLoaded: false,
  integrationsReady: false,
};
function node(tag, cls, text) {
  const el = document.createElement(tag);
  if (cls) el.className = cls;
  if (text != null) el.textContent = text;
  return el;
}
function button(label, cls, handler) {
  const el = node("button", cls, label);
  el.type = "button";
  el.addEventListener("click", handler);
  return el;
}
function safeUrl(value) {
  if (typeof value !== "string") return null;
  try {
    const url = new URL(value);
    return ["https:", "http:"].includes(url.protocol) && !url.username && !url.password ? url.href : null;
  } catch {
    return null;
  }
}
function link(label, href) {
  const url = safeUrl(href);
  if (!url) return node("span", "", label);
  const el = node("a", "", label);
  el.href = url;
  el.target = "_blank";
  el.rel = "noopener noreferrer";
  return el;
}
function readRoute() {
  const [view, raw = ""] = location.hash.slice(1).split(/\?(.*)/s);
  const p = new URLSearchParams(raw);
  return {
    view: Object.hasOwn(titles, view) ? view : "news",
    q: p.get("q") || "",
    source: p.get("source") || "",
    category: p.get("category") || "",
    scope: p.get("scope") || "",
  };
}
function updateRoute(patch, replace = false, scroll = false) {
  const next = { ...state.route, ...patch };
  const params = new URLSearchParams();
  if (next.view === "news")
    for (const k of ["q", "category", "source", "scope"]) if (next[k]) params.set(k, next[k]);
  const hash = "#" + next.view + (params.size ? "?" + params : "");
  if (location.hash !== hash) history[replace ? "replaceState" : "pushState"](null, "", hash);
  activate(next, scroll);
}
function activate(route, scroll = false) {
  clearTimeout(state.searchTimer);
  const old = state.route;
  state.route = route;
  for (const s of document.querySelectorAll("[data-view]")) s.hidden = s.dataset.view !== route.view;
  for (const a of document.querySelectorAll("[data-nav]")) {
    if (a.dataset.nav === route.view) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
  $("title").textContent = titles[route.view];
  document.title = titles[route.view] + " · YourRSS";
  $("query").value = route.q;
  renderFilters();
  if (
    route.view === "news" &&
    (old.view !== "news" ||
      old.source !== route.source ||
      old.category !== route.category ||
      old.scope !== route.scope ||
      old.q !== route.q)
  ) {
    loadNews();
  }
  if (route.view === "sources") renderDirectory();
  if (route.view === "agents" && !state.integrationsReady) loadIntegrations();
  if (scroll) {
    window.scrollTo(0, 0);
    $("main").focus({ preventScroll: true });
  }
}
async function json(path, options) {
  const res = await fetch(path, { cache: "no-store", ...options });
  if (!res.ok) throw new Error("HTTP " + res.status);
  return res.json();
}
function asDate(value) {
  if (value == null || value === "") return null;
  const d = new Date(value);
  return Number.isFinite(d.getTime()) ? d : null;
}
function stamp(value) {
  const d = asDate(value);
  return d ? dayKey.format(d) + " " + clock.format(d) : "—";
}
function fmt(value) {
  return typeof value === "number" && Number.isFinite(value) ? integer.format(value) : "—";
}
function empty(heading, message) {
  const box = node("div", "empty");
  box.append(node("h3", "", heading), node("p", "", message));
  return box;
}
function issue(area, msg = "") {
  if (msg) state.errors.set(area, msg);
  else state.errors.delete(area);
  $("notice").textContent = [...state.errors.values()].join("　");
  $("notice").hidden = !state.errors.size;
}
function dot(category) {
  const mark = node("i", "topic-dot");
  mark.style.setProperty("--topic-color", colors[category] || "#758878");
  mark.setAttribute("aria-hidden", "true");
  return mark;
}
function renderFilters() {
  const topics = [...new Set(state.sources.map((s) => s.category).filter(Boolean))];
  const nav = $("topic-nav"),
    select = $("topic-select");
  const category = state.route.category;
  if (category && !topics.includes(category)) topics.push(category);
  nav.replaceChildren();
  select.replaceChildren();
  for (const name of ["", ...topics]) {
    const label = name || "全部主题";
    const btn = button("", "", () =>
      updateRoute({ view: "news", category: name, source: "", q: state.route.q }, false, true),
    );
    btn.setAttribute("aria-pressed", String(state.route.view === "news" && category === name));
    btn.append(dot(name), document.createTextNode(label));
    nav.append(btn);
    select.add(new Option(label, name));
  }
  select.value = category;
  const source = $("source-select");
  source.replaceChildren(new Option("全部订阅源", ""));
  const scopes = new Set(state.sources.map((s) => s.scope).filter(Boolean));
  if (state.route.scope) scopes.add(state.route.scope);
  if (scopes.size) {
    const relation = node("optgroup");
    relation.label = "来源关系";
    for (const scope of scopes) {
      const option = new Option(scope, "scope:" + scope);
      option.dataset.scope = scope;
      option.selected = scope === state.route.scope && !state.route.source;
      relation.append(option);
    }
    source.append(relation);
  }
  const channelGroup = node("optgroup");
  channelGroup.label = "单个频道";
  const channels = state.sources.filter((s) => !category || s.category === category);
  if (state.route.source && !channels.some((s) => s.id === state.route.source))
    channels.push({ id: state.route.source, name: state.route.source });
  for (const s of channels) {
    const option = new Option(s.name, s.id);
    option.selected = s.id === state.route.source;
    channelGroup.append(option);
  }
  source.append(channelGroup);
  const active = [
    state.route.category,
    state.route.scope,
    state.byId.get(state.route.source)?.name || state.route.source,
    state.route.q && "“" + state.route.q + "”",
  ].filter(Boolean);
  $("active-filters").hidden = !active.length;
  $("filter-description").textContent = active.join(" / ");
  $("news-title").textContent = state.route.category || (state.route.q ? "搜索结果" : "最新报道");
}
function renderStatus() {
  const status = state.status;
  $("metric-sources").textContent = fmt(status?.sources ?? (state.metaLoaded ? state.sources.length : null));
  $("metric-articles").textContent = fmt(status?.articles);
  $("metric-healthy").textContent = fmt(status?.healthy);
  const busy = Boolean(status?.refreshing || state.posting);
  $("refresh").disabled = busy;
  $("refresh").setAttribute("aria-busy", String(busy));
  $("refresh").lastElementChild.textContent = busy ? "正在刷新" : "刷新订阅";
  $("sync").textContent = busy
    ? "正在检查订阅更新"
    : status?.updatedAt
      ? "最近同步 " + stamp(status.updatedAt)
      : status
        ? "等待首次同步"
        : "正在读取本机记录";
  $("service-lamp").className = "lamp " + (state.connected ? "ok" : status ? "error" : "");
  $("service-text").textContent = state.connected ? "本地服务在线" : status ? "本地服务断开" : "正在连接";
}
function story(item) {
  const src = state.byId.get(item.sourceId);
  const article = node("article", "story");
  const published = asDate(item.publishedAt);
  const time = node(published ? "time" : "span", "story-time", published ? clock.format(published) : "—");
  if (published) {
    time.dateTime = published.toISOString();
    time.title = stamp(item.publishedAt);
  } else time.title = "来源未提供发布时间";
  const body = node("div", "story-body"),
    meta = node("div", "story-meta");
  meta.append(dot(src?.category), node("span", "source-name", src?.name || item.sourceId));
  if (src?.category) meta.append(node("span", "separator"), node("span", "", src.category));
  const title = node("h3");
  title.append(link(item.title, item.url));
  body.append(meta, title);
  if (item.summary) {
    const display = state.expanded.has(item.id);
    const summary = node("p", "summary" + (display ? "" : " collapsed"), item.summary);
    const toggle = button(display ? "收起摘要" : "展开摘要", "expander", () => {
      const open = !state.expanded.has(item.id);
      if (open) state.expanded.add(item.id);
      else state.expanded.delete(item.id);
      summary.classList.toggle("collapsed", !open);
      toggle.textContent = open ? "收起摘要" : "展开摘要";
      toggle.setAttribute("aria-expanded", String(open));
    });
    toggle.setAttribute("aria-expanded", String(display));
    toggle.hidden = !display;
    body.append(summary, toggle);
  }
  const arrow = node("span", "story-arrow", "↗");
  arrow.setAttribute("aria-hidden", "true");
  article.append(time, body, arrow);
  return article;
}
function itemsFragment(items, previousDay) {
  const f = document.createDocumentFragment();
  let day = previousDay;
  for (const item of items) {
    const d = asDate(item.publishedAt),
      k = d ? dayKey.format(d) : "undated";
    if (k !== day) {
      f.append(node("div", "day", d ? dayName.format(d) : "来源未提供发布时间"));
      day = k;
    }
    f.append(story(item));
  }
  return f;
}
function syncExcerpts() {
  if (state.route.view !== "news") return;
  for (const p of $("stories").querySelectorAll(".summary.collapsed"))
    p.nextElementSibling.hidden = p.scrollHeight <= p.clientHeight + 1;
}
function countAndMore() {
  const shown = state.rows.length;
  $("news-count").textContent =
    state.busy && !shown
      ? "正在读取…"
      : state.total != null
        ? "已显示 " + fmt(shown) + " / " + fmt(state.total) + " 条"
        : "已显示 " + fmt(shown) + " 条";
  $("more").hidden = !state.cursor;
  $("more").disabled = state.busy;
  $("more").textContent = state.busy ? "正在读取…" : "加载更多报道 ↓";
  $("stories").setAttribute("aria-busy", String(state.busy));
}
function emptyNews() {
  if (state.route.q || state.route.source || state.route.category || state.route.scope)
    return empty("没有符合条件的报道", "可以移除筛选或更换关键词。");
  return state.status?.refreshing
    ? empty("正在收取第一批报道", "每个频道完成后，报道会陆续出现。")
    : empty("尚未收录新闻", "点击上方「刷新订阅」，或在订阅源目录查看抓取状态。");
}
async function loadNews(append = false, quiet = false) {
  if (append && (!state.cursor || state.busy)) return;
  const wanted = ++state.generation;
  state.controller?.abort();
  const controller = new AbortController();
  state.controller = controller;
  const { q, source, category, scope } = state.route;
  const params = new URLSearchParams({ limit: String(pageSize) });
  if (q) params.set("q", q);
  if (category) params.set("category", category);
  if (source) params.set("source", source);
  if (scope) params.set("scope", scope);
  if (append) params.set("cursor", state.cursor);
  if (!append && !quiet) {
    state.rows = [];
    state.total = null;
    state.cursor = null;
    state.expanded.clear();
    $("stories").replaceChildren(empty("正在读取报道", "正在查询本地新闻库…"));
  }
  state.busy = true;
  countAndMore();
  try {
    const page = await json("/api/v1/articles?" + params, { signal: controller.signal });
    if (wanted !== state.generation) return;
    if (!Array.isArray(page.items)) throw new Error("响应格式无效");
    const last = append && state.rows.length ? state.rows[state.rows.length - 1] : null;
    const lastDate = asDate(last?.publishedAt);
    const previousDay = !last ? null : lastDate ? dayKey.format(lastDate) : "undated";
    const seen = new Set(append ? state.rows.map((row) => row.id) : []);
    const batch = page.items.filter((item) => {
      if (seen.has(item.id)) return false;
      seen.add(item.id);
      return true;
    });
    const fragment = itemsFragment(batch, previousDay);
    state.rows = append ? state.rows.concat(batch) : batch;
    state.total = typeof page.total === "number" ? page.total : null;
    state.cursor = page.nextCursor || null;
    if (append) $("stories").append(fragment);
    else $("stories").replaceChildren(state.rows.length ? fragment : emptyNews());
    requestAnimationFrame(syncExcerpts);
    issue("news");
  } catch (e) {
    if (wanted !== state.generation || controller.signal.aborted) return;
    issue("news", "读取新闻失败（" + e.message + "）。");
    if (!state.rows.length) {
      const box = empty("无法读取新闻库", "请确认本地服务仍在运行。");
      box.append(button("重新读取", "quiet", () => loadNews()));
      $("stories").replaceChildren(box);
    }
  } finally {
    if (wanted === state.generation) {
      state.busy = false;
      countAndMore();
    }
  }
}
function detail(s) {
  const row = node("details", "source-record");
  row.open = state.openSources.has(s.id);
  row.addEventListener("toggle", () => {
    if (row.isConnected) {
      if (row.open) state.openSources.add(s.id);
      else state.openSources.delete(s.id);
    }
  });
  const top = node("summary"),
    logo = node("span", "dir-icon", Array.from(s.name).slice(0, 2).join("").toUpperCase());
  logo.setAttribute("aria-hidden", "true");
  const name = node("span", "dir-main");
  name.append(
    node("strong", "", s.name),
    node("small", "", [s.category, s.scope].filter(Boolean).join(" / ")),
  );
  const badge = node(
    "span",
    "status " + (statusNames[s.status] ? s.status : ""),
    statusNames[s.status] || "未知状态",
  );
  const chevron = node("span", "chevron");
  chevron.setAttribute("aria-hidden", "true");
  top.append(logo, name, badge, node("span", "dir-total", fmt(s.count) + " 条"), chevron);
  const body = node("div", "detail-body"),
    dl = node("dl");
  for (const [k, v] of [
    ["接入价格", s.accessPrice],
    ["使用授权", s.reuse],
    ["上次检查", stamp(s.checkedAt)],
    ["上次成功", stamp(s.lastSuccess)],
    ["抓取提示", s.error],
  ]) {
    if (v) dl.append(node("dt", "", k), node("dd", "", v));
  }
  const actions = node("div", "detail-actions");
  actions.append(
    button("查看此源报道", "dir-open", () =>
      updateRoute({ view: "news", category: "", scope: "", source: s.id, q: "" }, false, true),
    ),
  );
  for (const [label, target] of [
    ["RSS 原址", s.url],
    ["发布方网站", s.site],
    ["授权条款", s.termsUrl],
  ])
    if (safeUrl(target)) actions.append(link(label, target));
  body.append(dl, actions);
  row.append(top, body);
  return row;
}
function renderDirectory() {
  const q = $("dir-query").value.trim().toLocaleLowerCase(),
    status = $("dir-status").value;
  const root = $("directory"),
    frag = document.createDocumentFragment();
  const sources = state.sources.filter(
    (s) =>
      (!status || s.status === status) &&
      [s.name, s.category, s.scope].some((k) => (k || "").toLocaleLowerCase().includes(q)),
  );
  const excluded = state.excluded.filter((s) =>
    [s.name, s.reason].some((k) => (k || "").toLocaleLowerCase().includes(q)),
  );
  if (status === "excluded") {
    for (const s of excluded) {
      const el = node("div", "excluded-list");
      el.append(node("strong", "", s.name), node("p", "", s.reason));
      frag.append(el);
    }
    $("directory-count").textContent = fmt(excluded.length) + " 项未接入";
    if (!excluded.length) frag.append(empty("没有匹配的来源", "可更换关键词或抓取状态。"));
  } else {
    for (const s of sources) frag.append(detail(s));
    $("directory-count").textContent = fmt(sources.length) + " 个频道";
    if (!sources.length)
      frag.append(
        empty(
          state.metaLoaded ? "没有匹配的频道" : "等待读取订阅目录",
          state.metaLoaded ? "可更换关键词或抓取状态。" : "连接成功后会显示频道和授权信息。",
        ),
      );
  }
  root.replaceChildren(frag);
}
async function loadCatalog() {
  try {
    const d = await json("/api/v1/sources");
    if (!Array.isArray(d.sources)) throw new Error("响应格式无效");
    state.sources = d.sources;
    state.byId = new Map(d.sources.map((s) => [s.id, s]));
    state.excluded = Array.isArray(d.excluded) ? d.excluded : [];
    state.metaLoaded = true;
    issue("catalog");
    renderFilters();
    if (state.route.view === "sources") renderDirectory();
    if (state.route.view === "news" && state.rows.length && $("stories").querySelector(".story")) {
      $("stories").replaceChildren(itemsFragment(state.rows, null));
      requestAnimationFrame(syncExcerpts);
    }
  } catch (e) {
    issue("catalog", "暂时无法读取订阅目录（" + e.message + "）。");
  }
}
function schedule(delay) {
  clearTimeout(state.pollTimer);
  if (!document.hidden) state.pollTimer = setTimeout(sync, delay);
}
async function sync() {
  if (state.polling) return;
  state.polling = true;
  try {
    const prev = state.status;
    state.status = await json("/api/v1/status");
    state.connected = true;
    issue("status");
    const changed =
      !prev ||
      prev.articles !== state.status.articles ||
      prev.updatedAt !== state.status.updatedAt ||
      prev.healthy !== state.status.healthy ||
      Boolean(prev.refreshing) !== Boolean(state.status.refreshing);
    if (changed || !state.metaLoaded || state.errors.has("catalog")) await loadCatalog();
    if (
      (changed || state.errors.has("news")) &&
      state.route.view === "news" &&
      !state.busy &&
      state.rows.length <= pageSize
    )
      await loadNews(false, true);
  } catch (e) {
    state.connected = false;
    issue("status", "无法连接本地服务（" + e.message + "）。请确认 YourRSS 正在运行。");
  } finally {
    state.polling = false;
    renderStatus();
    schedule(!state.connected ? 8000 : state.status?.refreshing ? 2200 : 18000);
  }
}
async function refresh() {
  if (state.posting || state.status?.refreshing) return;
  state.posting = true;
  renderStatus();
  try {
    await json("/api/v1/refresh", { method: "POST" });
    issue("refresh");
    if (state.route.view === "news" && state.rows.length > pageSize) {
      await loadNews(false, true);
    }
    await sync();
  } catch (e) {
    issue("refresh", "未能请求刷新（" + e.message + "），请重新尝试。");
  } finally {
    state.posting = false;
    renderStatus();
  }
}
async function copy(control) {
  const value = $(control.dataset.copy).textContent,
    original = control.dataset.label || control.textContent;
  control.dataset.label = original;
  try {
    await navigator.clipboard.writeText(value);
    control.textContent = "已复制";
    $("copy-status").textContent = original + "成功";
  } catch {
    const range = document.createRange();
    range.selectNodeContents($(control.dataset.copy));
    const selection = getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    control.textContent = "已选中，请复制";
    $("copy-status").textContent = "内容已选中，请使用系统复制快捷键";
  }
  clearTimeout(control.copyTimer);
  control.copyTimer = setTimeout(() => {
    control.textContent = original;
  }, 2000);
}
async function loadIntegrations() {
  try {
    const info = await json("/api/v1/integrations");
    if (!info?.mcp?.mcpServers?.yourrss) return;
    $("mcp-config").textContent = JSON.stringify(info.mcp, null, 2);
    $("mcp-intro").textContent =
      "将以下配置加入支持 stdio 的本机 Agent 客户端。命令和数据目录已按当前看板填写，连接后即可检索同一个新闻库。";
    state.integrationsReady = true;
  } catch {
    // Older servers can still use the PATH-based configuration shown initially.
  }
}
function boot() {
  $("edition").textContent = dayName.format(new Date());
  $("host").textContent = location.host;
  $("mcp-config").textContent = JSON.stringify(
    { mcpServers: { yourrss: { command: "yourrss", args: ["mcp"] } } },
    null,
    2,
  );
  $("http-code").textContent = 'curl "' + location.origin + '/api/v1/articles?limit=5"';
  $("refresh").addEventListener("click", refresh);
  $("more").addEventListener("click", () => loadNews(true));
  $("query").addEventListener("input", (e) => {
    clearTimeout(state.searchTimer);
    const q = e.target.value.trim();
    state.searchTimer = setTimeout(() => updateRoute({ q }, true), 220);
  });
  $("source-select").addEventListener("change", (e) => {
    const option = e.target.selectedOptions[0];
    updateRoute({ source: option.dataset.scope ? "" : option.value, scope: option.dataset.scope || "" });
  });
  $("topic-select").addEventListener("change", (e) => updateRoute({ category: e.target.value, source: "" }));
  $("clear-filters").addEventListener("click", () =>
    updateRoute({ category: "", source: "", scope: "", q: "" }),
  );
  $("dir-query").addEventListener("input", renderDirectory);
  $("dir-status").addEventListener("change", renderDirectory);
  document.querySelectorAll("[data-copy]").forEach((el) => el.addEventListener("click", () => copy(el)));
  document.querySelector(".skip").addEventListener("click", (e) => {
    e.preventDefault();
    $("main").focus();
  });
  document.querySelectorAll("[data-nav],.brand").forEach((a) =>
    a.addEventListener("click", (e) => {
      if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
      e.preventDefault();
      updateRoute({ view: a.dataset.nav || "news" }, false, true);
    }),
  );
  window.addEventListener("hashchange", () => activate(readRoute(), true));
  window.addEventListener("resize", syncExcerpts);
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) clearTimeout(state.pollTimer);
    else sync();
  });
  document.addEventListener("keydown", (e) => {
    if (
      e.key !== "/" ||
      e.ctrlKey ||
      e.metaKey ||
      e.altKey ||
      /INPUT|SELECT|TEXTAREA/.test(e.target.tagName) ||
      state.route.view === "agents"
    )
      return;
    e.preventDefault();
    $(state.route.view === "news" ? "query" : "dir-query").focus();
  });
  activate(state.route);
  renderStatus();
  if (state.route.view === "news") loadNews();
  sync();
}
boot();
