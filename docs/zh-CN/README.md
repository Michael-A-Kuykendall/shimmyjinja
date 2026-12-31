# shimmyjinja — 纯 Rust 聊天模板渲染器

**语言：** [English](../../README.md) · **简体中文** · [繁體中文](../zh-TW/README.md)

**0.6.0 行为变更**。这是用 Rust 实现的 Jinja 子集，用于渲染聊天模板。

## 使用方法

```toml
[dependencies]
shimmyjinja = "0.6.0"
```

推荐使用返回 `Result` 的非 panic API：`try_render_chat_template` 或 `try_render_chat_template_with_context`。对模板错误进行显式处理，不要假定任意 Jinja2 扩展都被支持。可用语法和接口以[英文 README](../../README.md)及[公开 Rust API](https://docs.rs/shimmyjinja)为准。

支持反向和指定步长的切片、跨循环保留 `namespace` 字段、`split`、`strip`、`lstrip`、`rstrip` 和 `strftime_now`（UTC）。`render_strict_at` 可指定时间。`raise_exception` 会返回模板提供的错误消息。`render_strict` 会指出不支持的过滤器（如 `tojson`）、函数、测试、方法或切片目标。

## 稳定性与许可

0.5.0 将内部 `ast`、`eval`、`lexer`、`parser` 模块改为 `pub(crate)`；下游不应将这些内部模块视作稳定接口。参阅[变更记录](../../CHANGELOG.md)。许可证为 **MIT**，参阅[LICENSE](../../LICENSE)。

## 相关项目

[Shimmy](https://github.com/Michael-A-Kuykendall/shimmy) · [Airframe](https://github.com/Michael-A-Kuykendall/airframe) · [英文 README](../../README.md)。

英文 API 和版本记录为权威依据；本翻译不保证完整 Jinja2 兼容性。

英文完整说明：[What it does](../../README.md#what-it-does) · [Supported Jinja2 subset](../../README.md#supported-jinja2-subset) · [Template fixtures](../../README.md#template-fixtures-not-inference-certification) · [Quick start](../../README.md#quick-start) · [Testing](../../README.md#testing) · [Design goals](../../README.md#design-goals) · [Governance](../../README.md#governance--contributions) · [License](../../README.md#license) · [Support](../../README.md#support)