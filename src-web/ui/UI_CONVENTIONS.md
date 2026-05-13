# TierFlow 前端 UI 约定（便于 AI 与协作）

## 1. 令牌与主题

- **颜色、间距、圆角、阴影**：只使用 [`tokens.css`](tokens.css) 中的 `--tf-*` CSS 变量。
- **禁止**：在组件样式里写散落 hex 色值或无序的 `px` 魔术数字（若确需新数值，先加变量再使用）。
- **明暗**：通过 `prefers-color-scheme` 切换；若日后做手动主题，可在 `html` 上增加 `data-theme` 并在 tokens 中覆盖变量。

## 2. 类名（`tf-` 前缀）

- 容器：`.tf-shell`、`.tf-panel`、`.tf-stack`
- 导航：`.tf-tabs`、`.tf-tab`、`.tf-tab--active`
- 按钮：`.tf-btn`、`.tf-btn--primary`、`.tf-btn--ghost`
- 表单：`.tf-field`、`.tf-field__label`、`.tf-input`、`.tf-textarea`
- 反馈：`.tf-alert`、`.tf-alert--error`、`.tf-alert--success`

**AI 新增界面时**：主操作使用 `.tf-btn.tf-btn--primary`，块级内容包在 `.tf-panel` 内。

## 3. 可访问性

- 标签页按钮建议加 `role="tab"` 与 `aria-selected`。
- 可聚焦控件依赖 `.tf-btn:focus-visible` / `.tf-input:focus` 的环形高亮，请勿去掉 outline 而不给替代样式。

## 4. 排版

- 正文 UI：`--tf-font-ui`（已含西文与「苹方 / 微软雅黑」等中文栈）。
- 路径与 TOML：`--tf-font-mono`，用 `.tf-code-block`、`.tf-inline-code` 或 `.tf-textarea`。
