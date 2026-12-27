#!/usr/bin/env python3
"""Локальный предпросмотр README.md в оформлении страницы репозитория GitHub.

Генерирует <корень репозитория>/preview.html: шапка и вкладки репозитория
в стиле GitHub, карточка README.md и сам README, отрендеренный через
GitHub-flavored Markdown (marked, встроенный офлайн) с github-markdown-css.
Работает переключатель Preview/Code и светлая/тёмная тема; скриншоты и
LICENSE открываются локально, внешние ссылки — в новой вкладке.

Зависимостей нет: только Python 3.8+ и файлы из scripts/preview/.
По умолчанию готовый preview.html открывается в браузере (--no-open — не открывать).
"""
from __future__ import annotations

import argparse
import html
import sys
import webbrowser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = Path(__file__).resolve().parent / "preview"
OUTPUT = ROOT / "preview.html"


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except FileNotFoundError:
        sys.exit(f"Не найден файл: {path}")
    except OSError as exc:
        sys.exit(f"Не удалось прочитать {path}: {exc}")


def icon(name: str, size: int = 16) -> str:
    """Небольшие octicon-подобные SVG для навигации GitHub."""
    paths = {
        "repo": "M2 2.5A2.5 2.5 0 0 1 4.5 0h8.75a.75.75 0 0 1 .75.75v12.5a.75.75 0 0 1-.75.75h-2.5a.75.75 0 0 1 0-1.5h1.75v-2h-8a1 1 0 0 0-.714 1.7.75.75 0 1 1-1.072 1.05A2.495 2.495 0 0 1 2 11.5Zm10.5-1h-8a1 1 0 0 0-1 1v6.708A2.486 2.486 0 0 1 4.5 9h8ZM5 12.25a.25.25 0 0 1 .25-.25h3.5a.25.25 0 0 1 .25.25v3.25a.25.25 0 0 1-.4.2l-1.45-1.087a.249.249 0 0 0-.3 0L5.4 15.7a.25.25 0 0 1-.4-.2Z",
        "code": "m11.28 2.53 4.25 4.25a.75.75 0 0 1 0 1.06l-4.25 4.25a.75.75 0 1 1-1.06-1.06L13.69 7.5 10.22 4.03a.75.75 0 0 1 1.06-1.5Zm-6.56 0a.75.75 0 0 1 1.06 1.06L2.31 7.5l3.47 3.47a.75.75 0 1 1-1.06 1.06L.47 7.78a.75.75 0 0 1 0-1.06l4.25-4.25Z",
        "issue": "M8 9.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3ZM8 0a8 8 0 1 1 0 16A8 8 0 0 1 8 0ZM1.5 8a6.5 6.5 0 1 0 13 0 6.5 6.5 0 0 0-13 0Z",
        "pr": "M1.5 3.25a2.25 2.25 0 1 1 3 2.122v5.256a2.251 2.251 0 1 1-1.5 0V5.372A2.25 2.25 0 0 1 1.5 3.25Zm5.677-.177L11.2 3.75a.25.25 0 0 1 .25.25v4.628a2.25 2.25 0 1 1-1.5 0V5.5L6.03 4.573a.75.75 0 0 1 1.147-.966ZM3 2.25a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Zm9.5 8a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Zm-9.5.75a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Z",
        "play": "M8 0a8 8 0 1 1 0 16A8 8 0 0 1 8 0ZM1.5 8a6.5 6.5 0 1 0 13 0 6.5 6.5 0 0 0-13 0Zm4.879-2.773 4.264 2.559a.25.25 0 0 1 0 .428l-4.264 2.559A.25.25 0 0 1 6 10.559V5.442a.25.25 0 0 1 .379-.215Z",
        "table": "M0 1.75C0 .784.784 0 1.75 0h12.5C15.216 0 16 .784 16 1.75v12.5A1.75 1.75 0 0 1 14.25 16H1.75A1.75 1.75 0 0 1 0 14.25Zm6.5 4.75v8h7.75a.25.25 0 0 0 .25-.25V6.5Zm8-1.5V1.75a.25.25 0 0 0-.25-.25H6.5V5Zm-13 1.5v7.75c0 .138.112.25.25.25H5v-8ZM5 5V1.5H1.75a.25.25 0 0 0-.25.25V5Z",
        "shield": "M7.467.133a1.748 1.748 0 0 1 1.066 0l5.25 1.68A1.75 1.75 0 0 1 15 3.48V7c0 1.566-.32 3.182-1.303 4.682-.983 1.498-2.585 2.813-5.032 3.855a1.697 1.697 0 0 1-1.33 0c-2.447-1.042-4.049-2.357-5.032-3.855C1.32 10.182 1 8.566 1 7V3.48a1.75 1.75 0 0 1 1.217-1.667Zm.61 1.429a.25.25 0 0 0-.153 0l-5.25 1.68a.25.25 0 0 0-.174.238V7c0 1.358.275 2.666 1.057 3.86.784 1.194 2.121 2.34 4.366 3.297a.2.2 0 0 0 .154 0c2.245-.956 3.582-2.104 4.366-3.298C13.225 9.666 13.5 8.36 13.5 7V3.48a.251.251 0 0 0-.174-.237l-5.25-1.68ZM8.75 4.75v3a.75.75 0 0 1-1.5 0v-3a.75.75 0 0 1 1.5 0ZM8.75 10a.75.75 0 0 1-1.5 0v-.5a.75.75 0 0 1 1.5 0Z",
        "graph": "M1.5 1.75V13.5h13.75a.75.75 0 0 1 0 1.5H.75a.75.75 0 0 1-.75-.75V1.75a.75.75 0 0 1 1.5 0Zm14.28 2.53-5.25 5.25a.75.75 0 0 1-1.06 0L7 7.06 4.28 9.78a.75.75 0 0 1-1.06-1.06l3.25-3.25a.75.75 0 0 1 1.06 0L10 7.94l4.72-4.72a.75.75 0 1 1 1.06 1.06Z",
        "eye": "M8 2c1.981 0 3.671.992 4.933 2.078 1.27 1.091 2.187 2.345 2.637 3.023a1.62 1.62 0 0 1 0 1.798c-.45.678-1.367 1.932-2.637 3.023C11.67 13.008 9.981 14 8 14c-1.981 0-3.671-.992-4.933-2.078C1.797 10.83.88 9.576.43 8.898a1.62 1.62 0 0 1 0-1.798c.45-.677 1.367-1.931 2.637-3.022C4.33 2.992 6.019 2 8 2ZM1.679 7.932a.12.12 0 0 0 0 .136c.411.622 1.241 1.75 2.366 2.717C5.176 11.758 6.527 12.5 8 12.5c1.473 0 2.825-.742 3.955-1.715 1.124-.967 1.954-2.096 2.366-2.717a.12.12 0 0 0 0-.136c-.412-.621-1.242-1.75-2.366-2.717C10.824 4.242 9.473 3.5 8 3.5c-1.473 0-2.825.742-3.955 1.715-1.124.967-1.954 2.096-2.366 2.717ZM8 10a2 2 0 1 1-.001-3.999A2 2 0 0 1 8 10Z",
        "fork": "M5 5.372v.878c0 .414.336.75.75.75h4.5a.75.75 0 0 0 .75-.75v-.878a2.25 2.25 0 1 1 1.5 0v.878a2.25 2.25 0 0 1-2.25 2.25h-1.5v2.128a2.251 2.251 0 1 1-1.5 0V8.5h-1.5A2.25 2.25 0 0 1 3.5 6.25v-.878a2.25 2.25 0 1 1 1.5 0ZM5 3.25a.75.75 0 1 0-1.5 0 .75.75 0 0 0 1.5 0Zm6.75.75a.75.75 0 1 0 0-1.5.75.75 0 0 0 0 1.5Zm-3 8.75a.75.75 0 1 0-1.5 0 .75.75 0 0 0 1.5 0Z",
        "star": "M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.751.751 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Zm0 2.445L6.615 5.5a.75.75 0 0 1-.564.41l-3.097.45 2.24 2.184a.75.75 0 0 1 .216.664l-.528 3.084 2.769-1.456a.75.75 0 0 1 .698 0l2.77 1.456-.53-3.084a.75.75 0 0 1 .216-.664l2.24-2.183-3.096-.45a.75.75 0 0 1-.564-.41L8 2.694Z",
        "book": "M0 1.75A.75.75 0 0 1 .75 1h4.253c1.227 0 2.317.59 3 1.501A3.743 3.743 0 0 1 11.006 1h4.245a.75.75 0 0 1 .75.75v10.5a.75.75 0 0 1-.75.75h-4.507a2.25 2.25 0 0 0-1.591.659l-.622.621a.75.75 0 0 1-1.06 0l-.622-.621A2.25 2.25 0 0 0 5.258 13H.75a.75.75 0 0 1-.75-.75Zm7.251 10.324.004-5.073-.002-2.253A2.25 2.25 0 0 0 5.003 2.5H1.5v9h3.757a3.75 3.75 0 0 1 1.994.574ZM8.755 4.75l-.004 7.322a3.752 3.752 0 0 1 1.992-.572H14.5v-9h-3.495a2.25 2.25 0 0 0-2.25 2.25Z",
        "law": "M8.75.75V2h.985c.304 0 .603.08.867.231l1.29.736c.038.022.08.033.124.033h2.234a.75.75 0 0 1 0 1.5h-.427l2.111 4.692a.75.75 0 0 1-.154.838l-.53-.53.529.531-.001.002-.002.002-.006.006-.006.005-.01.01-.045.04c-.21.176-.441.327-.686.45C14.556 10.78 13.88 11 13 11a4.498 4.498 0 0 1-2.023-.454 3.544 3.544 0 0 1-.686-.45l-.045-.04-.016-.015-.006-.006-.004-.004v-.001a.75.75 0 0 1-.154-.838L12.178 4.5h-.162c-.305 0-.604-.079-.868-.231l-1.29-.736a.245.245 0 0 0-.124-.033H8.75V13h2.5a.75.75 0 0 1 0 1.5h-6.5a.75.75 0 0 1 0-1.5h2.5V3.5h-.984a.245.245 0 0 0-.124.033l-1.289.737c-.265.15-.564.23-.869.23h-.162l2.112 4.692a.75.75 0 0 1-.154.838l-.53-.53.529.531-.001.002-.002.002-.006.006-.016.015-.045.04c-.21.176-.441.327-.686.45C4.556 10.78 3.88 11 3 11a4.498 4.498 0 0 1-2.023-.454 3.544 3.544 0 0 1-.686-.45l-.045-.04-.016-.015-.006-.006-.004-.004v-.001a.75.75 0 0 1-.154-.838L2.178 4.5H1.75a.75.75 0 0 1 0-1.5h2.234a.249.249 0 0 0 .125-.033l1.288-.737c.265-.15.564-.23.869-.23h.984V.75a.75.75 0 0 1 1.5 0Zm2.945 8.477c.285.135.718.273 1.305.273s1.02-.138 1.305-.273L13 6.327Zm-10 0c.285.135.718.273 1.305.273s1.02-.138 1.305-.273L3 6.327Z",
        "sun": "M8 12a4 4 0 1 1 0-8 4 4 0 0 1 0 8Zm0-1.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Zm5.657-8.157a.75.75 0 0 1 0 1.061l-1.061 1.06a.749.749 0 0 1-1.275-.326.749.749 0 0 1 .215-.734l1.06-1.06a.75.75 0 0 1 1.06 0Zm-9.193 9.193a.75.75 0 0 1 0 1.06l-1.06 1.061a.75.75 0 1 1-1.061-1.06l1.06-1.061a.75.75 0 0 1 1.061 0ZM8 0a.75.75 0 0 1 .75.75v1.5a.75.75 0 0 1-1.5 0V.75A.75.75 0 0 1 8 0ZM3 8a.75.75 0 0 1-.75.75H.75a.75.75 0 0 1 0-1.5h1.5A.75.75 0 0 1 3 8Zm13 0a.75.75 0 0 1-.75.75h-1.5a.75.75 0 0 1 0-1.5h1.5A.75.75 0 0 1 16 8Zm-8 5a.75.75 0 0 1 .75.75v1.5a.75.75 0 0 1-1.5 0v-1.5A.75.75 0 0 1 8 13Zm3.536-1.464a.75.75 0 0 1 1.06 0l1.061 1.06a.75.75 0 0 1-1.06 1.061l-1.061-1.06a.75.75 0 0 1 0-1.061ZM2.343 2.343a.75.75 0 0 1 1.061 0l1.06 1.061a.751.751 0 0 1-.018 1.042.751.751 0 0 1-1.042.018l-1.06-1.06a.75.75 0 0 1 0-1.06Z",
        "moon": "M9.598 1.591a.749.749 0 0 1 .785-.175 7.001 7.001 0 1 1-8.967 8.967.75.75 0 0 1 .961-.96 5.5 5.5 0 0 0 7.046-7.046.75.75 0 0 1 .175-.786Zm1.616 1.945a7 7 0 0 1-7.678 7.678 5.499 5.499 0 1 0 7.678-7.678Z",
    }
    return (
        f'<svg class="octicon octicon-{name}" viewBox="0 0 16 16" width="{size}" height="{size}" '
        f'aria-hidden="true" focusable="false"><path d="{paths[name]}"></path></svg>'
    )


def github_mark(size: int = 32) -> str:
    return (
        f'<svg viewBox="0 0 24 24" width="{size}" height="{size}" aria-hidden="true" '
        'focusable="false"><path fill="currentColor" d="M12.5.75C6.146.75 1 5.896 1 12.25c0 5.089 '
        '3.292 9.387 7.863 10.91.575.101.79-.244.79-.546 0-.273-.014-1.178-.014-2.142-2.889.532-3.636-.704-3.866-1.35'
        '-.13-.331-.69-1.352-1.18-1.625-.402-.216-.977-.748-.014-.762.906-.014 1.553.834 1.769 1.179 1.035 1.74 '
        '2.688 1.25 3.349.948.1-.747.402-1.25.733-1.538-2.558-.288-5.234-1.28-5.234-5.675 0-1.253.45-2.288 '
        '1.178-3.093-.115-.287-.518-1.467.115-3.052 0 0 .964-.288 3.164 1.207a10.8 10.8 0 0 1 2.875-.388c.978 0 '
        '1.956.13 2.875.388 2.2-1.51 3.164-1.207 3.164-1.207.633 1.585.23 2.765.115 3.052.733.805 1.178 1.826 '
        '1.178 3.093 0 4.41-2.69 5.387-5.248 5.675.417.36.776 1.05.776 2.142 0 1.539-.014 3.052-.014 3.46 0 '
        '.302.216.662.79.546C20.208 21.637 23.5 17.34 23.5 12.25 23.5 5.896 18.354.75 12.5.75Z"></path></svg>'
    )


PAGE_CSS = r"""
:root {
  --gh-fg: #1f2328;
  --gh-muted: #59636e;
  --gh-border: #d1d9e0;
  --gh-border-muted: #d8dee4;
  --gh-canvas: #ffffff;
  --gh-subtle: #f6f8fa;
  --gh-hover: #eef1f4;
  --gh-accent: #0969da;
  --gh-accent-soft: #ddf4ff;
  --gh-danger: #cf222e;
  --font-stack: -apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans", Helvetica, Arial, sans-serif, "Apple Color Emoji", "Segoe UI Emoji";
  --mono-stack: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, "Liberation Mono", monospace;
}

html[data-theme="dark"] {
  --gh-fg: #e6edf3;
  --gh-muted: #9198a1;
  --gh-border: #3d444d;
  --gh-border-muted: #30363d;
  --gh-canvas: #0d1117;
  --gh-subtle: #151b23;
  --gh-hover: #212830;
  --gh-accent: #4493f8;
  --gh-accent-soft: rgba(56, 139, 253, .15);
  --gh-danger: #f85149;
}

* { box-sizing: border-box; }

html { background: var(--gh-canvas); color-scheme: light; }
html[data-theme="dark"] { color-scheme: dark; }

body {
  margin: 0;
  background: var(--gh-canvas);
  color: var(--gh-fg);
  font-family: var(--font-stack);
  font-size: 14px;
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}

[hidden] { display: none !important; }

a { color: var(--gh-accent); text-decoration: none; }
a:hover { text-decoration: underline; }

.octicon { display: inline-block; vertical-align: text-bottom; fill: currentColor; overflow: visible; }

/* Глобальная шапка GitHub */
.gh-top { background: var(--gh-subtle); border-bottom: 1px solid var(--gh-border); color: var(--gh-fg); }
.gh-top-inner {
  max-width: 1280px; margin: 0 auto; padding: 0 32px; min-height: 64px;
  display: flex; align-items: center; gap: 16px;
}
.gh-mark { display: inline-flex; align-items: center; justify-content: center; color: var(--gh-fg); flex: none; }
.gh-mark:hover { color: var(--gh-muted); text-decoration: none; }
.gh-nav { display: flex; align-items: center; gap: 4px; margin-left: 4px; }
.gh-nav span {
  display: inline-block; padding: 6px 10px; border-radius: 6px;
  font-size: 14px; font-weight: 600; line-height: 20px; color: var(--gh-fg); white-space: nowrap;
}
.gh-nav span:hover { background: rgba(208, 215, 222, .32); }
html[data-theme="dark"] .gh-nav span:hover { background: rgba(101, 108, 118, .3); }
.gh-top-actions { margin-left: auto; display: flex; align-items: center; gap: 12px; }
.gh-search {
  width: 240px; height: 32px; border: 1px solid var(--gh-border); border-radius: 6px;
  background: var(--gh-canvas); color: var(--gh-muted); font-size: 14px;
  display: flex; align-items: center; gap: 8px; padding: 0 10px;
}
.gh-search kbd {
  margin-left: auto; border: 1px solid var(--gh-border); border-radius: 4px;
  padding: 0 5px; font: 11px/18px var(--font-stack); color: var(--gh-muted); background: var(--gh-subtle);
}
.gh-signin {
  display: inline-flex; align-items: center; height: 32px; padding: 0 12px;
  border: 1px solid var(--gh-border); border-radius: 6px; background: var(--gh-subtle);
  color: var(--gh-fg); font-size: 14px; font-weight: 600; white-space: nowrap;
}
.gh-icon-btn {
  display: inline-flex; align-items: center; justify-content: center;
  width: 32px; height: 32px; padding: 0; cursor: pointer;
  border: 1px solid var(--gh-border); border-radius: 6px;
  background: var(--gh-subtle); color: var(--gh-muted);
}
.gh-icon-btn:hover { background: var(--gh-hover); color: var(--gh-fg); }
.gh-icon-btn .octicon-sun { display: none; }
html[data-theme="dark"] .gh-icon-btn .octicon-sun { display: inline-block; }
html[data-theme="dark"] .gh-icon-btn .octicon-moon { display: none; }

/* Шапка репозитория */
.repo-head { background: var(--gh-canvas); border-bottom: 1px solid var(--gh-border); }
.repo-head-inner { max-width: 1280px; margin: 0 auto; padding: 16px 32px 0; }
.repo-title-row { display: flex; align-items: center; gap: 16px; flex-wrap: wrap; padding-bottom: 8px; }
.repo-title { display: flex; align-items: center; gap: 8px; min-width: 0; font-size: 20px; line-height: 28px; }
.repo-title > .octicon { color: var(--gh-muted); flex: none; }
.repo-owner { color: var(--gh-muted); font-weight: 400; }
.repo-name { color: var(--gh-accent); font-weight: 600; }
.repo-name:hover { text-decoration: none; }
.repo-visibility {
  display: inline-flex; align-items: center; height: 20px; margin-left: 2px; padding: 0 8px;
  border: 1px solid var(--gh-border); border-radius: 2em; color: var(--gh-muted);
  font-size: 12px; font-weight: 500; line-height: 18px;
}
.repo-actions { margin-left: auto; display: flex; align-items: center; gap: 8px; }
.gh-btn {
  display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 12px;
  border: 1px solid var(--gh-border); border-radius: 6px; background: var(--gh-subtle);
  color: var(--gh-fg); font-size: 12px; font-weight: 600; white-space: nowrap;
}
.gh-btn .octicon { color: var(--gh-muted); }
.gh-btn:hover { background: var(--gh-hover); text-decoration: none; }

.repo-tabs { display: flex; align-items: center; gap: 4px; margin: 6px -8px 0; overflow-x: auto; scrollbar-width: none; }
.repo-tabs::-webkit-scrollbar { display: none; }
.repo-tab {
  display: inline-flex; align-items: center; gap: 8px; flex: none;
  padding: 8px 10px; border: 0; border-bottom: 2px solid transparent; border-radius: 6px 6px 0 0;
  color: var(--gh-fg); font-size: 14px; line-height: 20px; white-space: nowrap;
}
.repo-tab .octicon { color: var(--gh-muted); }
.repo-tab:hover { background: var(--gh-subtle); text-decoration: none; }
.repo-tab.active { font-weight: 600; border-bottom-color: #fd8c73; }
.repo-tab.active .octicon { color: var(--gh-fg); }

/* Содержимое страницы репозитория */
.repo-content {
  max-width: 1280px; margin: 0 auto; padding: 24px 32px 56px;
  display: grid; grid-template-columns: minmax(0, 1fr) 296px; gap: 24px; align-items: start;
}
.repo-main { min-width: 0; }

.readme-card {
  background: var(--gh-canvas); border: 1px solid var(--gh-border); border-radius: 6px; overflow: hidden;
}
.readme-card-head {
  display: flex; align-items: center; justify-content: space-between; gap: 16px;
  min-height: 48px; padding: 0 12px 0 16px; background: var(--gh-subtle); border-bottom: 1px solid var(--gh-border);
}
.readme-card-file { display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 600; color: var(--gh-fg); }
.readme-card-file .octicon { color: var(--gh-muted); }
.readme-toggle { display: inline-flex; align-items: center; gap: 4px; }
.readme-toggle .gh-btn {
  cursor: pointer; font-family: inherit; background: transparent;
  border-color: transparent; color: var(--gh-muted);
}
.readme-toggle .gh-btn:hover { background: var(--gh-hover); color: var(--gh-fg); }
.readme-toggle .gh-btn[aria-pressed="true"] {
  background: var(--gh-canvas); border-color: var(--gh-border); color: var(--gh-fg);
}
.readme-toggle .gh-btn[aria-pressed="true"] .octicon { color: var(--gh-fg); }

.readme-card .markdown-body { padding: 32px 40px; background-color: transparent; }

/* README в карточке: ширина задаётся карточкой, а не сайтом */
.readme-card .markdown-body { max-width: none; margin: 0; }
.markdown-body table img { max-width: 100%; height: auto; }
.markdown-body img { background-color: transparent; }
.markdown-body p > img:only-child { vertical-align: middle; }
.markdown-body a.preview-unpublished-link { color: var(--gh-accent); cursor: help; }

.raw-readme {
  margin: 0; padding: 16px 20px 24px; min-height: 420px; overflow-x: auto;
  background: var(--gh-canvas); color: var(--gh-fg);
  font: 12px/20px var(--mono-stack); tab-size: 4; white-space: pre;
}

.preview-note { margin: 12px 2px 0; color: var(--gh-muted); font-size: 12px; }
.preview-note code { font-family: var(--mono-stack); font-size: 11px; }

/* Боковая колонка */
.repo-side { color: var(--gh-fg); font-size: 14px; }
.side-section + .side-section { border-top: 1px solid var(--gh-border); margin-top: 20px; padding-top: 20px; }
.side-section h2 { margin: 0 0 8px; font-size: 16px; font-weight: 600; line-height: 24px; }
.about-desc { margin: 0 0 12px; line-height: 20px; }
.topics { display: flex; flex-wrap: wrap; gap: 6px; margin: 0 0 16px; padding: 0; list-style: none; }
.topic {
  display: inline-block; padding: 2px 10px; border-radius: 2em; background: var(--gh-accent-soft);
  color: var(--gh-accent); font-size: 12px; font-weight: 500; line-height: 20px;
}
.side-list { display: flex; flex-direction: column; gap: 8px; margin: 0; padding: 0; list-style: none; color: var(--gh-muted); }
.side-list li { display: flex; align-items: center; gap: 8px; line-height: 20px; }
.side-list .octicon { color: var(--gh-muted); flex: none; }
.side-list strong { color: var(--gh-fg); font-weight: 600; }
.lang-bar { display: flex; height: 8px; border-radius: 4px; overflow: hidden; background: #dea584; margin-bottom: 8px; }
.lang-bar span { display: block; height: 100%; background: #dea584; }
.lang-legend { display: flex; align-items: center; gap: 6px; font-size: 12px; color: var(--gh-fg); }
.lang-dot { width: 8px; height: 8px; border-radius: 50%; background: #dea584; flex: none; }

/* Адаптив */
@media (max-width: 1080px) {
  .gh-search { display: none; }
}
@media (max-width: 1011px) {
  .repo-content { grid-template-columns: minmax(0, 1fr); }
  .repo-side { display: none; }
}
@media (max-width: 767px) {
  .gh-nav { display: none; }
  .gh-top-inner, .repo-head-inner, .repo-content { padding-left: 16px; padding-right: 16px; }
  .repo-actions { display: none; }
  .readme-card .markdown-body { padding: 24px 20px; }
  .readme-toggle .gh-btn span { display: none; }
}
"""

THEME_INIT_JS = """
(function () {
  var KEY = 'rghub-preview-theme';
  var theme = null;
  try { theme = localStorage.getItem(KEY); } catch (e) {}
  if (theme !== 'light' && theme !== 'dark') {
    theme = window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }
  document.documentElement.setAttribute('data-theme', theme);
  var light = document.getElementById('theme-light');
  var dark = document.getElementById('theme-dark');
  if (light && dark) { light.disabled = theme === 'dark'; dark.disabled = theme !== 'dark'; }
})();
"""


def build_html(markdown_text: str, marked_js: str, light_css: str, dark_css: str) -> str:
    source_html = html.escape(markdown_text, quote=False)
    markers = "".join(f'<span>{name}</span>' for name in ("Product", "Solutions", "Resources", "Open Source", "Enterprise", "Pricing"))
    tabs = [
        ("code", "Code", True),
        ("issue", "Issues", False),
        ("pr", "Pull requests", False),
        ("play", "Actions", False),
        ("table", "Projects", False),
        ("shield", "Security and quality", False),
        ("graph", "Insights", False),
    ]
    tabs_html = "\n          ".join(
        f'<span class="repo-tab{" active" if active else ""}">{icon(ic)}<span>{label}</span></span>'
        for ic, label, active in tabs
    )
    return f"""<!doctype html>
<html lang="ru" data-theme="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<title>RGHub · GitHub — предпросмотр README</title>
<style id="theme-light">
{light_css}
</style>
<style id="theme-dark" disabled>
{dark_css}
</style>
<style>
{PAGE_CSS}
</style>
<script>
{THEME_INIT_JS}
</script>
</head>
<body>
<header class="gh-top">
  <div class="gh-top-inner">
    <span class="gh-mark" aria-label="GitHub">{github_mark(32)}</span>
    <nav class="gh-nav" aria-label="GitHub">{markers}</nav>
    <div class="gh-top-actions">
      <span class="gh-search">Type <kbd>/</kbd></span>
      <span class="gh-signin">Sign in</span>
      <button type="button" class="gh-icon-btn" id="theme-toggle" title="Сменить тему" aria-label="Сменить тему">{icon("moon")}{icon("sun")}</button>
    </div>
  </div>
</header>

<div class="repo-head">
  <div class="repo-head-inner">
    <div class="repo-title-row">
      <div class="repo-title">
        {icon("repo", 16)}
        <span class="repo-name">RGHub</span>
        <span class="repo-visibility">Public</span>
      </div>
      <div class="repo-actions" aria-hidden="true">
        <span class="gh-btn">{icon("eye", 14)}Watch</span>
        <span class="gh-btn">{icon("fork", 14)}Fork</span>
        <span class="gh-btn">{icon("star", 14)}Star</span>
      </div>
    </div>
    <nav class="repo-tabs" aria-label="Repository">
      {tabs_html}
    </nav>
  </div>
</div>

<main class="repo-content">
  <div class="repo-main">
    <div class="readme-card">
      <div class="readme-card-head">
        <div class="readme-card-file">{icon("book", 16)}<span>README.md</span></div>
        <div class="readme-toggle" role="group" aria-label="Режим просмотра README">
          <button type="button" class="gh-btn" id="btn-preview" aria-pressed="true">{icon("eye", 14)}<span>Preview</span></button>
          <button type="button" class="gh-btn" id="btn-code" aria-pressed="false">{icon("code", 14)}<span>Code</span></button>
        </div>
      </div>
      <article id="readme" class="markdown-body"></article>
      <pre id="raw-view" class="raw-readme" hidden></pre>
    </div>
    <p class="preview-note">Локальный предпросмотр · GitHub-flavored Markdown · <code>scripts/preview_readme.py</code></p>
  </div>

  <aside class="repo-side" aria-label="О репозитории">
    <section class="side-section">
      <h2>About</h2>
      <p class="about-desc">Лёгкая настройка мышей Logitech G напрямую по HID++ 2.0: подсветка, DPI, кнопки, игровые пресеты, частота опроса и профили. Без G HUB, драйверов и телеметрии.</p>
      <ul class="topics">
        <li class="topic">logitech</li>
        <li class="topic">hidpp</li>
        <li class="topic">gaming-mouse</li>
        <li class="topic">rust</li>
        <li class="topic">windows</li>
        <li class="topic">webview2</li>
      </ul>
      <ul class="side-list">
        <li>{icon("book")}<span><strong>Readme</strong></span></li>
        <li>{icon("law")}<span><strong>MIT license</strong></span></li>
        <li>{icon("star")}<span>Windows x64 · Rust 2021</span></li>
      </ul>
    </section>
    <section class="side-section">
      <h2>Languages</h2>
      <div class="lang-bar"><span style="width: 100%"></span></div>
      <div class="lang-legend"><i class="lang-dot"></i><strong>Rust</strong><span>100%</span></div>
    </section>
  </aside>
</main>

<textarea id="readme-source" hidden aria-hidden="true">{source_html}</textarea>
<script>
{marked_js}
</script>
<script>
(function () {{
  var KEY = 'rghub-preview-theme';
  var root = document.documentElement;
  var lightStyle = document.getElementById('theme-light');
  var darkStyle = document.getElementById('theme-dark');
  var themeBtn = document.getElementById('theme-toggle');
  themeBtn.addEventListener('click', function () {{
    var next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
    root.setAttribute('data-theme', next);
    lightStyle.disabled = next === 'dark';
    darkStyle.disabled = next !== 'dark';
    try {{ localStorage.setItem(KEY, next); }} catch (e) {{}}
  }});

  var source = document.getElementById('readme-source').value;
  var article = document.getElementById('readme');
  var raw = document.getElementById('raw-view');
  var previewBtn = document.getElementById('btn-preview');
  var codeBtn = document.getElementById('btn-code');

  function setView(mode) {{
    var code = mode === 'code';
    article.hidden = code;
    raw.hidden = !code;
    previewBtn.setAttribute('aria-pressed', String(!code));
    codeBtn.setAttribute('aria-pressed', String(code));
  }}

  if (typeof marked === 'undefined') {{
    article.textContent = source;
  }} else {{
    marked.use({{ gfm: true, breaks: false }});
    article.innerHTML = marked.parse(source);
    var links = article.querySelectorAll('a[href]');
    for (var i = 0; i < links.length; i++) {{
      var a = links[i];
      var href = a.getAttribute('href') || '';
      if (/^https?:\\/\\//i.test(href)) {{
        a.setAttribute('target', '_blank');
        a.setAttribute('rel', 'noopener noreferrer');
      }} else if (href.indexOf('../../') === 0) {{
        a.setAttribute('href', '#');
        a.setAttribute('title', 'Ссылка заработает после публикации репозитория на GitHub');
        a.classList.add('preview-unpublished-link');
      }} else if (href.charAt(0) !== '#' && href.indexOf('mailto:') !== 0) {{
        a.setAttribute('target', '_blank');
        a.setAttribute('rel', 'noopener noreferrer');
      }}
    }}
  }}
  raw.textContent = source;
  previewBtn.addEventListener('click', function () {{ setView('preview'); }});
  codeBtn.addEventListener('click', function () {{ setView('code'); }});
}})();
</script>
</body>
</html>
"""


def main() -> int:
    parser = argparse.ArgumentParser(description="Собрать preview.html в стиле GitHub из README.md")
    parser.add_argument("--no-open", action="store_true", help="не открывать готовую страницу в браузере")
    args = parser.parse_args()

    markdown_text = read_text(ROOT / "README.md")
    marked_js = read_text(ASSETS / "marked.umd.js").replace("//# sourceMappingURL=marked.umd.js.map", "")
    light_css = read_text(ASSETS / "github-markdown-light.css")
    dark_css = read_text(ASSETS / "github-markdown-dark.css")

    if "</script" in marked_js.lower():
        sys.exit("marked.umd.js содержит </script> и не может быть встроен как есть")
    for name, css in (("github-markdown-light.css", light_css), ("github-markdown-dark.css", dark_css)):
        if "</style" in css.lower():
            sys.exit(f"{name} содержит </style> и не может быть встроен как есть")

    page = build_html(markdown_text, marked_js, light_css, dark_css)
    try:
        OUTPUT.write_text(page, encoding="utf-8", newline="\n")
    except OSError as exc:
        sys.exit(f"Не удалось записать {OUTPUT}: {exc}")

    print(f"Готово: {OUTPUT} ({OUTPUT.stat().st_size:,} байт)".replace(",", " "))
    if not args.no_open:
        webbrowser.open(OUTPUT.as_uri())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
