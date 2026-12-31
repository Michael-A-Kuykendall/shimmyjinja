# shimmyjinja

> **0.6.0 行为变更**。详见[简体中文](docs/zh-CN/README.md)或[繁體中文](docs/zh-TW/README.md)。支持反向和指定步长的切片、跨循环保留 `namespace` 字段、`split`、`strip`、`lstrip`、`rstrip` 和 `strftime_now`（UTC）。`render_strict_at` 可指定时间。`raise_exception` 会返回模板提供的错误消息。`render_strict` 会指出不支持的过滤器（如 `tojson`）、函数、测试、方法或切片目标。


[![crates.io](https://img.shields.io/crates/v/shimmyjinja.svg)](https://crates.io/crates/shimmyjinja)
[![docs.rs](https://docs.rs/shimmyjinja/badge.svg)](https://docs.rs/shimmyjinja)
[![CI](https://github.com/Michael-A-Kuykendall/shimmyjinja/actions/workflows/ci.yml/badge.svg)](https://github.com/Michael-A-Kuykendall/shimmyjinja/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

纯 Rust 实现的 Jinja 风格子集模板渲染器，专为 Hugging Face `chat_template` 字符串设计。  
无需 Python 或 `transformers`；GGUF 模板可由 ShimmyTok 读取，再交给 shimmyjinja 渲染。

本库是 **shimmy** 推理生态系统的一部分：

| 库 | 功能 |
|---|---|
| **shimmyjinja** ← 当前库 | `chat_template` 字符串的 Jinja 风格子集渲染器 |
| [**shimmytok**](https://crates.io/crates/shimmytok) | 原生读取 GGUF 格式的分词器（BPE/SentencePiece） |
| [**airframe**](https://github.com/Michael-A-Kuykendall/airframe) | WebGPU 推理引擎，同时使用 shimmytok 和 shimmyjinja |
| [**shimmy**](https://github.com/Michael-A-Kuykendall/shimmy) | 基于 Airframe 的 OpenAI 兼容推理服务 |

---

## 功能介绍

部分 GGUF 模型文件中包含一个 `tokenizer.chat_template` 字段——这是一段 Jinja2 模板字符串，用于将对话消息列表格式化为模型所需的提示词。例如（TinyLlama）：

```jinja
{% for message in messages %}
{% if message['role'] == 'user' %}
<|user|>
{{ message['content'] }}{{ eos_token }}
{% endif %}
{% endfor %}
{% if add_generation_prompt %}<|assistant|>
{% endif %}
```

`shimmyjinja` 用纯 Rust 对此类模板进行求值。无需 Python 进程，无需 `jinja2` 依赖，无需调用 HuggingFace `transformers`。

---

## 支持的 Jinja2 特性

以下是实现的部分语法；这不是任意模板均兼容的保证：

| 特性 | 示例 |
|---|---|
| `for` 循环 | `{% for message in messages %}...{% endfor %}` |
| `if` / `elif` / `else` | `{% if message['role'] == 'user' %}` |
| 字符串拼接 | `'<s>' + message['content']` |
| 比较运算 | `==`、`!=`、`<`、`>`、`<=`、`>=` |
| 布尔逻辑 | `and`、`or`、`not` |
| 成员检测 | `in`、`not in` |
| 内联三元表达式 | `'yes' if flag else 'no'` |
| `namespace()` | `{% set ns = namespace(found=false) %}` |
| `set` / 点式 `set` | `{% set ns.found = true %}` |
| `raise_exception()` | 返回模板指定的错误消息 |
| 方法调用 | `message.get('content', '')` |
| 上下文变量 | `bos_token`、`eos_token`、`add_generation_prompt` |
| 方括号访问 | `message['role']` |

### 模板测试样例（不代表推理认证）

TinyLlama · Llama 3.2 · Mistral · Gemma 2 · Phi-3 / Phi-3.5 · Qwen 2 · Qwen 3 · DeepSeek-LLM

---

## 快速上手

```toml
[dependencies]
shimmyjinja = "0.6.0"
```

```rust
use shimmyjinja::{ChatMessage, RenderContext, render_chat_template_with_context};

let template = r#"{% for message in messages %}{{'<|im_start|>' + message['role'] + '\n' + message['content'] + '<|im_end|>' + '\n'}}{% endfor %}{% if add_generation_prompt %}{{'<|im_start|>assistant\n'}}{% endif %}"#;

let messages = vec![
    ChatMessage { role: "user".into(), content: "你好！".into() },
];

let mut ctx = RenderContext::new();
ctx.set_var("bos_token", "<s>");
ctx.set_var("eos_token", "</s>");
ctx.set_flag("add_generation_prompt", true);

let prompt = render_chat_template_with_context(template, &messages, &ctx);
// "<|im_start|>user\n你好！<|im_end|>\n<|im_start|>assistant\n"
```

### 与 GGUF 文件配合使用

搭配 [shimmytok](https://crates.io/crates/shimmytok) 直接从模型文件中提取模板和 token 字符串：

```rust
use shimmytok::Tokenizer;

let tok = Tokenizer::from_gguf_file("model.gguf")?;
let template = tok.chat_template().unwrap();
let bos = tok.bos_token();
let eos = tok.eos_token();
// 然后使用 shimmyjinja 进行渲染（如上所示）
```

---

## 测试

```bash
cargo test   # 集成、基于属性和文档测试
```

测试套件涵盖：

- **边界测试** — 通过公开渲染 API 验证词法分析、解析及求值行为
- **模板测试** — 使用内嵌的聊天模板。
- **GGUF 提取测试** — 文件不存在时跳过。
- **属性测试** — 检查渲染结果。

---

## 设计目标

- **日期格式** — 使用 `chrono` 处理 UTC 时间。
- **`cargo publish` 友好** — 无 `build.rs`，无 C/C++ 编译，无 bindgen。
- **显式换行语义** — 引擎不会凭空生成换行符；所有空白均来自 JSON 解码后的模板字符串。
- **模板错误快速失败** — 请使用返回 `Result` 的公开 `try_render_chat_template_with_context`；内部解析器不是公共接口。

---

## 许可证

MIT — 详见 [LICENSE](LICENSE)。

---

[English README](README.md) · [简体中文现行指南](docs/zh-CN/README.md) · [繁體中文](docs/zh-TW/README.md)
