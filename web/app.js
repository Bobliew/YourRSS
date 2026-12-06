"use strict";

const languageUrl = new URL(location.href);
let locale = languageUrl.searchParams.get("lang");
if (!["en", "zh-CN"].includes(locale)) {
  try { locale = localStorage.getItem("yourrss-language"); } catch {}
}
locale = locale === "en" ? "en" : "zh-CN";
const english = {
  "新闻收件箱": "News inbox",
  "订阅源目录": "Source directory",
  "连接你的 Agent": "Connect your agent",
  "财经市场": "Financial markets",
  "加密资产": "Crypto",
  "科技与 AI": "Tech & AI",
  "国际新闻": "World news",
  "体育": "Sports",
  "直接来源": "Direct source",
  "延伸订阅": "Additional feed",
  "全部主题": "All topics",
  "全部订阅源": "All sources",
  "来源关系": "Source relationship",
  "单个频道": "Channels",
  "搜索结果": "Search results",
  "最新报道": "Latest stories",
  "正在刷新": "Refreshing",
  "刷新订阅": "Refresh feeds",
  "正在检查订阅更新": "Checking feeds for updates",
  "最近同步 ": "Last synced ",
  "等待首次同步": "Waiting for the first sync",
  "正在读取本机记录": "Loading local records",
  "本地服务在线": "Local service online",
  "本地服务断开": "Local service disconnected",
  "正在连接": "Connecting",
  "来源未提供发布时间": "Publication time unavailable",
  "收起摘要": "Collapse summary",
  "展开摘要": "Expand summary",
  "正在读取…": "Loading…",
  "已显示 ": "Showing ",
  " 条": " items",
  "加载更多报道 ↓": "Load more stories ↓",
  "没有符合条件的报道": "No matching stories",
  "可以移除筛选或更换关键词。": "Clear a filter or try another keyword.",
  "正在收取第一批报道": "Fetching the first stories",
  "每个频道完成后，报道会陆续出现。": "Stories appear as each feed finishes.",
  "尚未收录新闻": "No stories yet",
  "点击上方「刷新订阅」，或在订阅源目录查看抓取状态。": "Select Refresh feeds above or check the source directory for fetch status.",
  "正在读取报道": "Loading stories",
  "正在查询本地新闻库…": "Searching the local news database…",
  "响应格式无效": "Invalid response format",
  "读取新闻失败（": "Could not load stories (",
  "）。": ").",
  "无法读取新闻库": "News database unavailable",
  "请确认本地服务仍在运行。": "Check that the local service is running.",
  "重新读取": "Retry",
  "未知状态": "Unknown",
  "接入价格": "Access cost",
  "使用授权": "Reuse terms",
  "上次检查": "Last checked",
  "上次成功": "Last successful fetch",
  "抓取提示": "Fetch details",
  "查看此源报道": "View stories from this source",
  "RSS 原址": "RSS feed",
  "发布方网站": "Publisher website",
  "授权条款": "License terms",
  " 项未接入": " excluded",
  "没有匹配的来源": "No matching sources",
  "可更换关键词或抓取状态。": "Try another keyword or fetch status.",
  " 个频道": " channels",
  "没有匹配的频道": "No matching channels",
  "等待读取订阅目录": "Loading source directory",
  "连接成功后会显示频道和授权信息。": "Channels and licensing information appear once connected.",
  "暂时无法读取订阅目录（": "Source directory unavailable (",
  "无法连接本地服务（": "Could not reach the local service (",
  "）。请确认 YourRSS 正在运行。": "). Check that YourRSS is running.",
  "未能请求刷新（": "Could not refresh feeds (",
  "），请重新尝试。": "). Please try again.",
  "已复制": "Copied",
  "成功": " succeeded",
  "已选中，请复制": "Selected for copying",
  "内容已选中，请使用系统复制快捷键": "Text selected. Use your system copy shortcut.",
  "将以下配置加入支持 stdio 的本机 Agent 客户端。命令和数据目录已按当前看板填写，连接后即可检索同一个新闻库。": "Add this configuration to a local agent client with stdio support. The command and data directory point to this dashboard’s news database.",
  "待抓取": "Pending",
  "正常": "Healthy",
  "暂无条目": "Empty",
  "读取失败": "Fetch failed",
  "未接入": "Excluded",
  "跳到主要内容": "Skip to content",
  "YourRSS 首页": "YourRSS home",
  "主导航": "Main navigation",
  "新闻流": "News",
  "订阅源": "Sources",
  "Agent 接入": "Agent setup",
  "按主题浏览": "Browse by topic",
  "主题频道": "Topics",
  "订阅频道": "Channels",
  "已收录条目": "Cached stories",
  "正常频道": "Healthy channels",
  "搜索新闻标题或摘要": "Search titles or summaries",
  "搜索新闻标题或摘要…": "Search titles or summaries…",
  "筛选新闻主题": "Filter by topic",
  "筛选订阅源": "Filter by source",
  "清除筛选 ×": "Clear filters ×",
  "搜索频道或主题": "Search channels or topics",
  "搜索频道或主题…": "Search channels or topics…",
  "筛选抓取状态": "Filter by fetch status",
  "全部状态": "All statuses",
  "Agent 接入方法": "Agent integration",
  "MCP 客户端": "MCP client",
  "将以下配置加入支持 stdio 的 Agent 客户端。请确保客户端能在 PATH 中找到 yourrss，或将 command 改为可执行文件的完整路径。": "Add this configuration to an agent client with stdio support. Put yourrss on PATH or set command to its absolute executable path.",
  "复制配置": "Copy configuration",
  "首次使用可调用": "On first use, call",
  "抓取订阅，再用": "to fetch feeds, then",
  "检索或用": "to search or",
  "读取条目。": "to read an article.",
  "本地服务运行时，可用任意 HTTP 客户端读取 JSON 新闻。使用 q、category 或 source 筛选，并用返回的 nextCursor 继续翻页。": "While the service is running, use any HTTP client to read news as JSON. Filter by q, category or source and use nextCursor to fetch the next page.",
  "复制命令": "Copy command",
  "查看 OpenAPI 接口定义 ↗": "View OpenAPI specification ↗",
  "命令行": "Command line",
  "时间均为北京时间（UTC+8）": "All times are Beijing time (UTC+8)",
  "YourRSS · 新闻收件箱": "YourRSS · News inbox"
};
function t(label) {
  return locale === "en" && Object.hasOwn(english, label) ? english[label] : label;
}

function setupLanguage() {
  document.documentElement.lang = locale;
  const toggle = document.getElementById("language");
  toggle.textContent = locale === "en" ? "中文" : "English";
  toggle.addEventListener("click", () => {
    const next = locale === "en" ? "zh-CN" : "en";
    const url = new URL(location.href);
    url.searchParams.set("lang", next);
    try { localStorage.setItem("yourrss-language", next); } catch {}
    location.assign(url);
  });
  if (locale !== "en") return;
  // Translate the initial HTML before inserting any publisher content.
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const text = walker.currentNode;
    const key = text.data.trim().replace(/\s+/g, " ");
    if (Object.hasOwn(english, key)) text.data = text.data.replace(text.data.trim(), english[key]);
  }
  for (const attr of ["aria-label", "placeholder"]) {
    for (const el of document.querySelectorAll("[" + attr + "]")) {
      el.setAttribute(attr, t(el.getAttribute(attr)));
    }
  }
}


const $ = (id) => document.getElementById(id);
const pageSize = 30;
const statusNames = { pending: t("待抓取"), ok: t("正常"), empty: t("暂无条目"), error: t("读取失败") };
const titles = { news: t("新闻收件箱"), sources: t("订阅源目录"), agents: t("连接你的 Agent") };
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
const dayName = new Intl.DateTimeFormat(locale, {
  timeZone: beijing,
  year: "numeric",
  month: "long",
  day: "numeric",
  weekday: "long",
});
const clock = new Intl.DateTimeFormat(locale, {
  timeZone: beijing,
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});
const integer = new Intl.NumberFormat(locale);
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
    const label = t(name) || t("全部主题");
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
  source.replaceChildren(new Option(t("全部订阅源"), ""));
  const scopes = new Set(state.sources.map((s) => s.scope).filter(Boolean));
  if (state.route.scope) scopes.add(state.route.scope);
  if (scopes.size) {
    const relation = node("optgroup");
    relation.label = t("来源关系");
    for (const scope of scopes) {
      const option = new Option(t(scope), "scope:" + scope);
      option.dataset.scope = scope;
      option.selected = scope === state.route.scope && !state.route.source;
      relation.append(option);
    }
    source.append(relation);
  }
  const channelGroup = node("optgroup");
  channelGroup.label = t("单个频道");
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
    t(state.route.category),
    t(state.route.scope),
    state.byId.get(state.route.source)?.name || state.route.source,
    state.route.q && "“" + state.route.q + "”",
  ].filter(Boolean);
  $("active-filters").hidden = !active.length;
  $("filter-description").textContent = active.join(" / ");
  $("news-title").textContent = t(state.route.category) || (state.route.q ? t("搜索结果") : t("最新报道"));
}
function renderStatus() {
  const status = state.status;
  $("metric-sources").textContent = fmt(status?.sources ?? (state.metaLoaded ? state.sources.length : null));
  $("metric-articles").textContent = fmt(status?.articles);
  $("metric-healthy").textContent = fmt(status?.healthy);
  const busy = Boolean(status?.refreshing || state.posting);
  $("refresh").disabled = busy;
  $("refresh").setAttribute("aria-busy", String(busy));
  $("refresh").lastElementChild.textContent = busy ? t("正在刷新") : t("刷新订阅");
  $("sync").textContent = busy
    ? t("正在检查订阅更新")
    : status?.updatedAt
      ? t("最近同步 ") + stamp(status.updatedAt)
      : status
        ? t("等待首次同步")
        : t("正在读取本机记录");
  $("service-lamp").className = "lamp " + (state.connected ? "ok" : status ? "error" : "");
  $("service-text").textContent = state.connected ? t("本地服务在线") : status ? t("本地服务断开") : t("正在连接");
}
function story(item) {
  const src = state.byId.get(item.sourceId);
  const article = node("article", "story");
  const published = asDate(item.publishedAt);
  const time = node(published ? "time" : "span", "story-time", published ? clock.format(published) : "—");
  if (published) {
    time.dateTime = published.toISOString();
    time.title = stamp(item.publishedAt);
  } else time.title = t("来源未提供发布时间");
  const body = node("div", "story-body"),
    meta = node("div", "story-meta");
  meta.append(dot(src?.category), node("span", "source-name", src?.name || item.sourceId));
  if (src?.category) meta.append(node("span", "separator"), node("span", "", t(src.category)));
  const title = node("h3");
  title.append(link(item.title, item.url));
  body.append(meta, title);
  if (item.summary) {
    const display = state.expanded.has(item.id);
    const summary = node("p", "summary" + (display ? "" : " collapsed"), item.summary);
    const toggle = button(display ? t("收起摘要") : t("展开摘要"), "expander", () => {
      const open = !state.expanded.has(item.id);
      if (open) state.expanded.add(item.id);
      else state.expanded.delete(item.id);
      summary.classList.toggle("collapsed", !open);
      toggle.textContent = open ? t("收起摘要") : t("展开摘要");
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
      f.append(node("div", "day", d ? dayName.format(d) : t("来源未提供发布时间")));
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
      ? t("正在读取…")
      : state.total != null
        ? t("已显示 ") + fmt(shown) + " / " + fmt(state.total) + t(" 条")
        : t("已显示 ") + fmt(shown) + t(" 条");
  $("more").hidden = !state.cursor;
  $("more").disabled = state.busy;
  $("more").textContent = state.busy ? t("正在读取…") : t("加载更多报道 ↓");
  $("stories").setAttribute("aria-busy", String(state.busy));
}
function emptyNews() {
  if (state.route.q || state.route.source || state.route.category || state.route.scope)
    return empty(t("没有符合条件的报道"), t("可以移除筛选或更换关键词。"));
  return state.status?.refreshing
    ? empty(t("正在收取第一批报道"), t("每个频道完成后，报道会陆续出现。"))
    : empty(t("尚未收录新闻"), t("点击上方「刷新订阅」，或在订阅源目录查看抓取状态。"));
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
    $("stories").replaceChildren(empty(t("正在读取报道"), t("正在查询本地新闻库…")));
  }
  state.busy = true;
  countAndMore();
  try {
    const page = await json("/api/v1/articles?" + params, { signal: controller.signal });
    if (wanted !== state.generation) return;
    if (!Array.isArray(page.items)) throw new Error(t("响应格式无效"));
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
    issue("news", t("读取新闻失败（") + e.message + t("）。"));
    if (!state.rows.length) {
      const box = empty(t("无法读取新闻库"), t("请确认本地服务仍在运行。"));
      box.append(button(t("重新读取"), "quiet", () => loadNews()));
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
    node("small", "", [t(s.category), t(s.scope)].filter(Boolean).join(" / ")),
  );
  const badge = node(
    "span",
    "status " + (statusNames[s.status] ? s.status : ""),
    statusNames[s.status] || t("未知状态"),
  );
  const chevron = node("span", "chevron");
  chevron.setAttribute("aria-hidden", "true");
  top.append(logo, name, badge, node("span", "dir-total", fmt(s.count) + t(" 条")), chevron);
  const body = node("div", "detail-body"),
    dl = node("dl");
  for (const [k, v] of [
    [t("接入价格"), s.accessPrice],
    [t("使用授权"), s.reuse],
    [t("上次检查"), stamp(s.checkedAt)],
    [t("上次成功"), stamp(s.lastSuccess)],
    [t("抓取提示"), s.error],
  ]) {
    if (v) dl.append(node("dt", "", k), node("dd", "", v));
  }
  const actions = node("div", "detail-actions");
  actions.append(
    button(t("查看此源报道"), "dir-open", () =>
      updateRoute({ view: "news", category: "", scope: "", source: s.id, q: "" }, false, true),
    ),
  );
  for (const [label, target] of [
    [t("RSS 原址"), s.url],
    [t("发布方网站"), s.site],
    [t("授权条款"), s.termsUrl],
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
      [s.name, s.category, s.scope, t(s.category), t(s.scope)].some((k) => (k || "").toLocaleLowerCase().includes(q)),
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
    $("directory-count").textContent = fmt(excluded.length) + t(" 项未接入");
    if (!excluded.length) frag.append(empty(t("没有匹配的来源"), t("可更换关键词或抓取状态。")));
  } else {
    for (const s of sources) frag.append(detail(s));
    $("directory-count").textContent = fmt(sources.length) + t(" 个频道");
    if (!sources.length)
      frag.append(
        empty(
          state.metaLoaded ? t("没有匹配的频道") : t("等待读取订阅目录"),
          state.metaLoaded ? t("可更换关键词或抓取状态。") : t("连接成功后会显示频道和授权信息。"),
        ),
      );
  }
  root.replaceChildren(frag);
}
async function loadCatalog() {
  try {
    const d = await json("/api/v1/sources");
    if (!Array.isArray(d.sources)) throw new Error(t("响应格式无效"));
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
    issue("catalog", t("暂时无法读取订阅目录（") + e.message + t("）。"));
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
    issue("status", t("无法连接本地服务（") + e.message + t("）。请确认 YourRSS 正在运行。"));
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
    issue("refresh", t("未能请求刷新（") + e.message + t("），请重新尝试。"));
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
    control.textContent = t("已复制");
    $("copy-status").textContent = original + t("成功");
  } catch {
    const range = document.createRange();
    range.selectNodeContents($(control.dataset.copy));
    const selection = getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    control.textContent = t("已选中，请复制");
    $("copy-status").textContent = t("内容已选中，请使用系统复制快捷键");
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
      t("将以下配置加入支持 stdio 的本机 Agent 客户端。命令和数据目录已按当前看板填写，连接后即可检索同一个新闻库。");
    state.integrationsReady = true;
  } catch {
    // Older servers can still use the PATH-based configuration shown initially.
  }
}
function boot() {
  setupLanguage();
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
