# shimmyjinja — 純 Rust 聊天範本轉譯器

**語言：** [English](../../README.md) · [简体中文](../zh-CN/README.md) · **繁體中文**

**0.6.0 行為變更**。這是 Rust 實作的 Jinja 子集，負責渲染聊天範本。

## 使用方式

```toml
[dependencies]
shimmyjinja = "0.6.0"
```

建議使用回傳 `Result` 的非 panic API：`try_render_chat_template` 或 `try_render_chat_template_with_context`。必須明確處理範本錯誤；不應假定任意 Jinja2 擴充功能均受支援。實際語法及介面請參閱[英文 README](../../README.md)與[公開 Rust API](https://docs.rs/shimmyjinja)。

支援反向及指定步長的切片、跨迴圈保留 `namespace` 欄位、`split`、`strip`、`lstrip`、`rstrip` 及 `strftime_now`（UTC）。`render_strict_at` 可指定時間。`raise_exception` 會回傳範本提供的錯誤訊息。`render_strict` 會指出不支援的篩選器（如 `tojson`）、函式、測試、方法或切片目標。

## 穩定性及授權

0.5.0 將內部 `ast`、`eval`、`lexer`、`parser` 模組改為 `pub(crate)`；下游不可將這些內部模組視為穩定 API。參閱[變更記錄](../../CHANGELOG.md)。授權為 **MIT**，請參閱[LICENSE](../../LICENSE)。

## 相關專案

[Shimmy](https://github.com/Michael-A-Kuykendall/shimmy) · [Airframe](https://github.com/Michael-A-Kuykendall/airframe) · [英文 README](../../README.md)。

英文 API 與版本記錄為權威依據；本翻譯不承諾完整 Jinja2 相容性。

英文完整說明：[What it does](../../README.md#what-it-does) · [Supported Jinja2 subset](../../README.md#supported-jinja2-subset) · [Template fixtures](../../README.md#template-fixtures-not-inference-certification) · [Quick start](../../README.md#quick-start) · [Testing](../../README.md#testing) · [Design goals](../../README.md#design-goals) · [Governance](../../README.md#governance--contributions) · [License](../../README.md#license) · [Support](../../README.md#support)